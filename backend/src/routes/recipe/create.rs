//! Port of `recipeyak.api.recipe_create_view`.
//!
//! POST /api/v1/recipes/

use axum::extract::State;
use cornucopia::client::GenericClient;
use cornucopia::client::Params as _;
use cornucopia::queries::recipe::{
    InsertIngredientsParams, InsertPrimaryImageParams, InsertRecipeParams, InsertScrapeParams,
    InsertSectionsParams, InsertStepsParams, InsertTimelineEventParams, RecipeIdBySourceParams,
    insert_ingredients, insert_primary_image, insert_recipe, insert_scrape, insert_sections,
    insert_steps, insert_timeline_event, recipe_id_by_source,
};
use cornucopia::queries::team::{ActiveTeamParams, active_team};
use serde::Deserialize;
use serde_json::json;
use serde_with::serde_as;
use url::Url;
use utoipa::ToSchema;

use crate::AppState;
use crate::error::ApiError;
use crate::extract::user::User;
use crate::extract::{Json, Trim};
use crate::ingredients::parse::parse_ingredient;
use crate::ordering::{FIRST_POSITION, position_after};
use crate::scrape::extract::IngredientGroup;
use crate::scrape::{Page, ScrapeError, Scraper};
use crate::serializers::recipe::Recipe;
use crate::versioning::save_recipe_version;

pub const MAX_BODY: usize = 10 * 1024 * 1024;

#[serde_as]
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct RecipeCreateParams {
    team: i32,
    #[serde(default)]
    #[serde_as(as = "Option<Trim>")]
    #[schema(required = false)]
    from_url: Option<String>,
    #[serde(default)]
    #[schema(required = false)]
    html: Option<String>,
    #[serde(default)]
    #[serde_as(as = "Option<Trim>")]
    #[schema(required = false)]
    name: Option<String>,
}

#[utoipa::path(
    post,
    path = "/api/v1/recipes/",
    operation_id = "RecipeCreate",
    request_body = RecipeCreateParams,
    responses((status = 200, description = "Successful response.", body = Recipe)),
)]
pub async fn create_view(
    State(state): State<AppState>,
    user: User,
    // No `Db`, so importing doesn't hold a connection while it waits on the
    // other site.
    Json(params): Json<RecipeCreateParams>,
) -> Result<Json<Recipe>, ApiError> {
    let team_id = params.team;
    active_team()
        .params(
            &state.pool.get().await?,
            &ActiveTeamParams {
                team_id,
                user_id: user.id,
            },
        )
        .opt()
        .await?
        .ok_or_else(|| ApiError::bad_request("unknown_team", "Unknown Team"))?;

    let recipe_id = match (params.from_url, params.html, params.name) {
        (Some(url), html, _) => import(&state, &user, team_id, &url, html).await?,
        (None, Some(_), _) => {
            return Err(ApiError::validation("from_url is required with html"));
        }
        (None, None, Some(name)) => create(&state, &user, team_id, &name).await?,
        // Django 500s
        (None, None, None) => return Err(ApiError::validation("name or from_url is required")),
    };

    let db = state.pool.get().await?;
    let recipe = Recipe::load(&db, &state.config.storage_url, &user, team_id, recipe_id).await?;
    Ok(Json(recipe))
}

async fn create(state: &AppState, user: &User, team_id: i32, name: &str) -> Result<i32, ApiError> {
    let mut db = state.pool.get().await?;
    let tx = db.transaction().await?;
    let recipe_id = insert_recipe()
        .params(
            &tx,
            &InsertRecipeParams {
                team_id,
                name,
                author: None::<&str>,
                source: None::<&str>,
                time: None::<&str>,
                servings: None::<&str>,
                scrape_id: None,
            },
        )
        .one()
        .await?;
    record_created(&tx, user, recipe_id).await?;
    tx.commit().await?;
    Ok(recipe_id)
}

/// The timeline event and first version, for once the recipe has everything.
async fn record_created(
    db: &impl GenericClient,
    user: &User,
    recipe_id: i32,
) -> Result<(), ApiError> {
    insert_timeline_event()
        .params(
            db,
            &InsertTimelineEventParams {
                action: "created",
                created_by_id: user.id,
                recipe_id,
                upload_id: None,
            },
        )
        .await?;
    save_recipe_version(db, recipe_id, Some(user.id), None).await?;
    Ok(())
}

impl From<ScrapeError> for ApiError {
    fn from(err: ScrapeError) -> Self {
        match err {
            ScrapeError::InvalidUrl | ScrapeError::NoRecipe => {
                tracing::info!(?err, "could not import recipe");
                ApiError::bad_request("invalid_url", "Invalid url.")
            }
            ScrapeError::Connection(err) => {
                tracing::info!(error = %format_args!("{err:#}"), "problem connecting to url");
                ApiError::bad_request("connection_error", "Problem connecting to url.")
            }
            ScrapeError::Internal(err) => ApiError::Internal(err),
        }
    }
}

struct Image {
    url: Url,
    key: String,
    content_type: String,
}

/// Creates a recipe from another site's, or finds the one that was already
/// imported from there.
async fn import(
    state: &AppState,
    user: &User,
    team_id: i32,
    url: &str,
    html: Option<String>,
) -> Result<i32, ApiError> {
    let scraper = Scraper::new(state.config.scrape_private_addresses)?;
    let page = match html {
        Some(html) => Page::from_html(url, html).await?,
        None => scraper.page(url).await?,
    };

    let source = &page.recipe.canonical_url;
    let existing = recipe_id_by_source()
        .params(
            &state.pool.get().await?,
            &RecipeIdBySourceParams { team_id, source },
        )
        .opt()
        .await?;
    if let Some(recipe_id) = existing {
        return Ok(recipe_id);
    }

    let image = save_image(state, &scraper, &page.recipe.image_urls).await?;
    save_import(state, user, team_id, &page, image, scraper.duration_sec()).await
}

async fn save_image(
    state: &AppState,
    scraper: &Scraper,
    urls: &[Url],
) -> Result<Option<Image>, ApiError> {
    let Some((url, body)) = scraper.largest_image(urls).await else {
        return Ok(None);
    };
    let extension = url
        .path()
        .rsplit('/')
        .next()
        .and_then(|name| name.rsplit_once('.'))
        .map(|(_, extension)| format!(".{extension}"))
        .unwrap_or_default();
    // uuid4().hex
    let key = format!("scraper/{:032x}{extension}", rand::random::<u128>());
    state
        .config
        .s3
        .put_object(&state.http, &key, &body.content_type, body.bytes)
        .await?;
    Ok(Some(Image {
        url,
        key,
        content_type: body.content_type,
    }))
}

async fn save_import(
    state: &AppState,
    user: &User,
    team_id: i32,
    page: &Page,
    image: Option<Image>,
    duration_sec: i32,
) -> Result<i32, ApiError> {
    let recipe = &page.recipe;
    let mut parsed = serde_json::to_value(recipe)?;
    parsed["image"] = json!(image.as_ref().map(|image| &image.url));

    let mut db = state.pool.get().await?;
    let tx = db.transaction().await?;
    let scrape_id = insert_scrape()
        .params(
            &tx,
            &InsertScrapeParams {
                html: &page.html,
                url: &page.url,
                duration_sec,
                parsed: parsed.to_string(),
            },
        )
        .one()
        .await?;
    let recipe_id = insert_recipe()
        .params(
            &tx,
            &InsertRecipeParams {
                team_id,
                name: fit(recipe_name(&recipe.title)),
                author: recipe.author.as_deref().map(fit),
                // Half a URL is no use.
                source: Some(recipe.canonical_url.as_str()).filter(|url| fit(url) == *url),
                time: recipe.total_time.as_deref().map(fit),
                servings: recipe.yields.as_deref().map(fit),
                scrape_id: Some(scrape_id),
            },
        )
        .one()
        .await?;
    if let Some(image) = image {
        insert_primary_image()
            .params(
                &tx,
                &InsertPrimaryImageParams {
                    scraped_by_id: user.id,
                    bucket: &state.config.s3.bucket,
                    key: &image.key,
                    recipe_id,
                    content_type: &image.content_type,
                },
            )
            .await?;
    }
    save_ingredients(&tx, recipe_id, &recipe.ingredient_groups).await?;
    insert_steps()
        .params(
            &tx,
            &InsertStepsParams {
                recipe_id,
                texts: &recipe.instructions,
                positions: &positions()
                    .take(recipe.instructions.len())
                    .collect::<Vec<_>>(),
            },
        )
        .await?;
    record_created(&tx, user, recipe_id).await?;
    tx.commit().await?;
    Ok(recipe_id)
}

/// A section per named group, which shares its positions with ingredients.
async fn save_ingredients(
    db: &impl GenericClient,
    recipe_id: i32,
    groups: &[IngredientGroup],
) -> Result<(), ApiError> {
    let mut next = positions();
    let mut titles = Vec::new();
    let mut section_positions = Vec::new();
    let mut ingredients = Vec::new();
    let mut ingredient_positions = Vec::new();
    for group in groups {
        if let Some(name) = &group.name {
            titles.push(fit(name));
            section_positions.extend(next.next());
        }
        for ingredient in &group.ingredients {
            ingredients.push(parse_ingredient(ingredient));
            ingredient_positions.extend(next.next());
        }
    }
    insert_sections()
        .params(
            db,
            &InsertSectionsParams {
                recipe_id,
                titles: &titles,
                positions: &section_positions,
            },
        )
        .await?;
    insert_ingredients()
        .params(
            db,
            &InsertIngredientsParams {
                recipe_id,
                quantities: &ingredients
                    .iter()
                    .map(|i| fit(&i.quantity))
                    .collect::<Vec<_>>(),
                names: &ingredients.iter().map(|i| fit(&i.name)).collect::<Vec<_>>(),
                descriptions: &ingredients
                    .iter()
                    .map(|i| fit(&i.description))
                    .collect::<Vec<_>>(),
                positions: &ingredient_positions,
                optionals: &ingredients.iter().map(|i| i.optional).collect::<Vec<_>>(),
            },
        )
        .await?;
    Ok(())
}

fn positions() -> impl Iterator<Item = String> {
    std::iter::successors(Some(FIRST_POSITION.to_owned()), |position| {
        Some(position_after(position))
    })
}

/// `_normalize_title`: "Easy Enchiladas Recipe" is "Easy Enchiladas".
fn recipe_name(title: &str) -> &str {
    let name = title
        .strip_suffix("Recipe")
        .or_else(|| title.strip_suffix("recipe"))
        .unwrap_or(title)
        .trim_end();
    if name.is_empty() { title } else { name }
}

/// As much of the text as the columns' `varchar(255)` holds. Django 500s when
/// it's longer.
fn fit(text: &str) -> &str {
    match text.char_indices().nth(255) {
        Some((end, _)) => &text[..end],
        None => text,
    }
}

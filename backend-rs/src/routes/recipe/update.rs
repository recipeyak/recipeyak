//! Port of `recipeyak.api.recipe_update_view`.
//!
//! PATCH /api/v1/recipes/{recipe_id}/

use axum::extract::State;
use chrono::{DateTime, Utc};
use cornucopia::client::Params as _;
use cornucopia::queries::recipe::{
    AddFavoriteParams, InsertTimelineEventParams, RecipeForUpdateParams, RecipeUploadExistsParams,
    RemoveFavoriteParams, UpdateRecipeParams, add_favorite, insert_timeline_event,
    recipe_for_update, recipe_upload_exists, remove_favorite, update_recipe,
};
use serde::Deserialize;
use utoipa::ToSchema;

use crate::AppState;
use crate::db::{Db, Tx};
use crate::error::{ApiError, OrNotFound};
use crate::extract::team::Team;
use crate::extract::user::User;
use crate::extract::{Json, Path, present};
use crate::realtime::publish_recipe;
use crate::recipe_change::{ChangeType, RecipeChange, record_changes};
use crate::serializers::recipe::Recipe;
use crate::versioning::save_recipe_version;

/// Fields left out are unchanged, and `null` clears them.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct RecipeUpdateParams {
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<String>, required = false)]
    name: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<String>, required = false)]
    author: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<String>, required = false)]
    time: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<Vec<String>>, required = false)]
    tags: Option<Option<Vec<String>>>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<String>, required = false)]
    servings: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<String>, required = false)]
    source: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<DateTime<Utc>>, required = false)]
    archived_at: Option<Option<DateTime<Utc>>>,
    #[serde(default)]
    #[schema(required = false)]
    user_favorite: Option<bool>,
    #[serde(default, deserialize_with = "present", rename = "primaryImageId")]
    #[schema(value_type = Option<String>, required = false)]
    primary_image_id: Option<Option<String>>,
}

#[utoipa::path(
    patch,
    path = "/api/v1/recipes/{recipe_id}/",
    operation_id = "RecipeUpdate",
    params(("recipe_id" = i32, Path)),
    request_body = RecipeUpdateParams,
    responses((status = 200, description = "Successful response.", body = Recipe)),
)]
pub async fn update_view(
    State(state): State<AppState>,
    user: User,
    team: Team,
    mut db: Db,
    Path(recipe_id): Path<i32>,
    Json(params): Json<RecipeUpdateParams>,
) -> Result<Json<Recipe>, ApiError> {
    let tx = db.transaction().await?;
    update(&tx, &user, team.id, recipe_id, params).await?;
    save_recipe_version(&tx, recipe_id, Some(user.id), None).await?;
    tx.commit().await?;

    publish_recipe(&state, recipe_id, team.id).await;

    let recipe = Recipe::load(&db, &state.config.storage_url, &user, team.id, recipe_id).await?;
    Ok(Json(recipe))
}

async fn update(
    tx: &Tx<'_>,
    user: &User,
    team_id: i32,
    recipe_id: i32,
    params: RecipeUpdateParams,
) -> Result<(), ApiError> {
    let recipe = recipe_for_update()
        .params(
            tx,
            &RecipeForUpdateParams {
                id: recipe_id,
                team_id,
            },
        )
        .opt()
        .await?
        .or_not_found()?;

    let trim = |value: Option<Option<String>>| value.map(|v| v.map(|v| v.trim().to_owned()));
    let name = trim(params.name);
    let author = trim(params.author);
    let source = trim(params.source);
    let servings = trim(params.servings);
    let time = trim(params.time);
    let tags = params.tags.map(|tags| {
        tags.map(|tags| {
            tags.iter()
                .map(|tag| tag.trim().to_owned())
                .collect::<Vec<_>>()
        })
    });

    let mut changes = Vec::new();
    let fields = [
        (&name, Some(&recipe.name), ChangeType::Name),
        (&author, recipe.author.as_ref(), ChangeType::Author),
        (&source, recipe.source.as_ref(), ChangeType::Source),
        (&servings, recipe.servings.as_ref(), ChangeType::Servings),
        (&time, recipe.time.as_ref(), ChangeType::Time),
    ];
    for (new, old, change_type) in fields {
        if let Some(new) = new
            && new.as_ref() != old
        {
            changes.push(RecipeChange {
                before: old.cloned().unwrap_or_default(),
                after: new.clone().unwrap_or_default(),
                change_type,
            });
        }
    }
    record_changes(tx, recipe_id, user.id, &changes).await?;

    if let Some(archived_at) = params.archived_at
        && archived_at != recipe.archived_at
    {
        let action = if archived_at.is_some() {
            "archived"
        } else {
            "unarchived"
        };
        timeline_event(tx, user.id, recipe_id, action, None).await?;
    }

    match params.user_favorite {
        Some(true) => {
            add_favorite()
                .params(
                    tx,
                    &AddFavoriteParams {
                        recipe_id,
                        user_id: user.id,
                    },
                )
                .await?;
        }
        Some(false) => {
            remove_favorite()
                .params(
                    tx,
                    &RemoveFavoriteParams {
                        recipe_id,
                        user_id: user.id,
                    },
                )
                .await?;
        }
        None => {}
    }

    let mut primary_image_id = recipe.primary_image_id;
    if let Some(new_id) = params.primary_image_id
        && new_id != recipe.primary_image_id.map(|id| id.to_string())
    {
        match new_id {
            None => {
                primary_image_id = None;
                timeline_event(tx, user.id, recipe_id, "remove_primary_image", None).await?;
            }
            Some(new_id) => {
                let upload_id = upload_on_recipe(tx, recipe_id, &new_id).await?.ok_or(
                    ApiError::bad_request(
                        "unknown_upload",
                        "Could not find upload with provided Id",
                    ),
                )?;
                primary_image_id = Some(upload_id);
                timeline_event(tx, user.id, recipe_id, "set_primary_image", Some(upload_id))
                    .await?;
            }
        }
    }

    // Django's `name` is required in the database, so clearing it is a 500
    // there; a validation error is kinder.
    let name = match name {
        Some(None) => return Err(ApiError::validation("name may not be null")),
        Some(Some(name)) => name,
        None => recipe.name,
    };
    update_recipe()
        .params(
            tx,
            &UpdateRecipeParams {
                name,
                author: author.unwrap_or(recipe.author),
                source: source.unwrap_or(recipe.source),
                time: time.unwrap_or(recipe.time),
                servings: servings.unwrap_or(recipe.servings),
                archived_at: params.archived_at.unwrap_or(recipe.archived_at),
                tags: tags.unwrap_or(recipe.tags),
                primary_image_id,
                id: recipe_id,
            },
        )
        .await?;
    Ok(())
}

/// `Upload.objects.filter(recipe=recipe, id=...).first()`, with ids that
/// aren't numbers not found rather than a 500.
async fn upload_on_recipe(
    tx: &Tx<'_>,
    recipe_id: i32,
    upload_id: &str,
) -> Result<Option<i32>, ApiError> {
    let Ok(id) = upload_id.parse() else {
        return Ok(None);
    };
    let exists = recipe_upload_exists()
        .params(tx, &RecipeUploadExistsParams { id, recipe_id })
        .one()
        .await?;
    Ok(exists.then_some(id))
}

async fn timeline_event(
    tx: &Tx<'_>,
    user_id: i32,
    recipe_id: i32,
    action: &str,
    upload_id: Option<i32>,
) -> Result<(), ApiError> {
    insert_timeline_event()
        .params(
            tx,
            &InsertTimelineEventParams {
                action,
                created_by_id: user_id,
                recipe_id,
                upload_id,
            },
        )
        .await?;
    Ok(())
}

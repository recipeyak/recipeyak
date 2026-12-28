//! Port of `recipeyak.api.export_recipes_list_view`: the team's recipes, or
//! one, as JSON or YAML to download.
//!
//! GET /recipes.{json,yaml,yml} and /recipes/{id}.{json,yaml,yml}

use axum::extract::{OriginalUri, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use cornucopia::client::Params as _;
use cornucopia::queries::export::{
    ExportItems, ExportRecipesParams, export_items, export_recipes, export_steps,
};
use rustc_hash::FxHashMap;
use serde::Serialize;

use crate::AppState;
use crate::error::ApiError;
use crate::extract::Path;
use crate::extract::team::Team;
use crate::extract::user::User;

pub const ALL_PATHS: [&str; 3] = ["/recipes.json", "/recipes.yaml", "/recipes.yml"];
/// One recipe's path is `{id}.{format}`, which is one segment to axum.
pub const ONE_PATH: &str = "/recipes/{file}";

/// Django's `fmt_dict` drops `[]`, `""`, `False` and `None` values; the
/// query returns blanks as NULL.
#[derive(Serialize)]
struct ExportRecipe {
    id: i32,
    #[serde(skip_serializing_if = "String::is_empty")]
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    author: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    time: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    source: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    ingredients: Vec<ExportItem>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    steps: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tags: Option<Vec<String>>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum ExportItem {
    Ingredient {
        #[serde(skip_serializing_if = "String::is_empty")]
        quantity: String,
        #[serde(skip_serializing_if = "String::is_empty")]
        name: String,
        #[serde(skip_serializing_if = "String::is_empty")]
        description: String,
        #[serde(skip_serializing_if = "is_false")]
        optional: bool,
    },
    Section {
        #[serde(skip_serializing_if = "String::is_empty")]
        section: String,
    },
}

fn is_false(value: &bool) -> bool {
    !value
}

#[derive(Clone, Copy)]
enum Format {
    Json,
    Yaml,
}

impl Format {
    fn parse(extension: &str) -> Option<Self> {
        match extension {
            "json" => Some(Format::Json),
            "yaml" | "yml" => Some(Format::Yaml),
            _ => None,
        }
    }

    fn render(self, value: &impl Serialize) -> Result<Response, ApiError> {
        Ok(match self {
            Format::Json => (
                [(header::CONTENT_TYPE, "application/json")],
                serde_json::to_string_pretty(value)?,
            ),
            Format::Yaml => (
                [(header::CONTENT_TYPE, "text/x-yaml")],
                serde_norway::to_string(value)?,
            ),
        }
        .into_response())
    }
}

pub async fn all_view(
    State(state): State<AppState>,
    OriginalUri(uri): OriginalUri,
    user: Result<User, ApiError>,
    team: Result<Team, ApiError>,
) -> Result<Response, ApiError> {
    let extension = uri.path().rsplit('.').next().unwrap_or_default();
    let format = Format::parse(extension).ok_or(ApiError::NotFound)?;
    export(state, &uri, user, team, None, format).await
}

pub async fn one_view(
    State(state): State<AppState>,
    OriginalUri(uri): OriginalUri,
    user: Result<User, ApiError>,
    team: Result<Team, ApiError>,
    Path(file): Path<String>,
) -> Result<Response, ApiError> {
    let (id, extension) = file.split_once('.').ok_or(ApiError::NotFound)?;
    let id: i32 = id
        .chars()
        .all(|c| c.is_ascii_digit())
        .then(|| id.parse().ok())
        .flatten()
        .ok_or(ApiError::NotFound)?;
    let format = Format::parse(extension).ok_or(ApiError::NotFound)?;
    export(state, &uri, user, team, Some(id), format).await
}

async fn export(
    state: AppState,
    uri: &axum::http::Uri,
    user: Result<User, ApiError>,
    team: Result<Team, ApiError>,
    recipe_id: Option<i32>,
    format: Format,
) -> Result<Response, ApiError> {
    // Signed out, Django's `redirect_to_login` sends you to log in first.
    if user.is_err() {
        let next = uri.path_and_query().map_or("/", |p| p.as_str());
        let next: String = url::form_urlencoded::byte_serialize(next.as_bytes())
            .collect::<String>()
            .replace("%2F", "/");
        // a 302, like Django's
        return Ok((
            StatusCode::FOUND,
            [(header::LOCATION, format!("/login/?next={next}"))],
        )
            .into_response());
    }
    let team = team?;
    let db = state.pool.get().await?;
    let rows = export_recipes()
        .params(
            &db,
            &ExportRecipesParams {
                recipe_id,
                team_id: team.id,
            },
        )
        .all()
        .await?;
    if recipe_id.is_some() && rows.is_empty() {
        return Ok(StatusCode::NOT_FOUND.into_response());
    }
    let ids: Vec<i32> = rows.iter().map(|r| r.id).collect();
    let mut items: FxHashMap<i32, Vec<ExportItem>> = FxHashMap::default();
    for item in export_items().bind(&db, &ids).all().await? {
        items.entry(item.recipe_id).or_default().push(item.into());
    }
    let mut steps: FxHashMap<i32, Vec<String>> = FxHashMap::default();
    for step in export_steps().bind(&db, &ids).all().await? {
        steps.entry(step.recipe_id).or_default().push(step.text);
    }
    let recipes: Vec<ExportRecipe> = rows
        .into_iter()
        .map(|r| ExportRecipe {
            ingredients: items.remove(&r.id).unwrap_or_default(),
            steps: steps.remove(&r.id).unwrap_or_default(),
            id: r.id,
            name: r.name,
            author: r.author,
            time: r.time,
            source: r.source,
            tags: r.tags,
        })
        .collect();
    match recipe_id {
        Some(_) => format.render(&recipes[0]),
        None => format.render(&recipes),
    }
}

impl From<ExportItems> for ExportItem {
    fn from(row: ExportItems) -> Self {
        match row.section {
            Some(section) => ExportItem::Section { section },
            None => ExportItem::Ingredient {
                quantity: row.quantity.unwrap_or_default(),
                name: row.name.unwrap_or_default(),
                description: row.description.unwrap_or_default(),
                optional: row.optional.unwrap_or_default(),
            },
        }
    }
}

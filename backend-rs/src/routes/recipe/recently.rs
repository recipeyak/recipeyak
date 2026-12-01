//! Ports of `recipeyak.api.recipe_recently_viewed_view` and
//! `recipe_recently_created_view`.
//!
//! GET /api/v1/recipes/recently_viewed
//! GET /api/v1/recipes/recently_created

use axum::extract::State;
use chrono::{DateTime, Utc};
use cornucopia::client::Params as _;
use cornucopia::queries::recently::{
    RecentlyViewedRecipesParams, recently_created_recipes, recently_viewed_recipes,
};
use serde::Serialize;
use url::Url;
use utoipa::ToSchema;

use crate::AppState;
use crate::db::Db;
use crate::error::ApiError;
use crate::extract::Json;
use crate::extract::team::Team;
use crate::extract::user::User;
use crate::urls::{avatar_url, public_url};

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct RecentRecipeImage {
    id: i32,
    url: String,
    #[schema(required)]
    background_url: Option<String>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RecentlyViewedRecipe {
    id: i32,
    name: String,
    #[schema(required)]
    author: Option<String>,
    #[schema(required)]
    archived_at: Option<DateTime<Utc>>,
    #[schema(required)]
    primary_image: Option<RecentRecipeImage>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RecentlyCreatedRecipe {
    id: i32,
    name: String,
    #[schema(required)]
    author: Option<String>,
    #[schema(required)]
    archived_at: Option<DateTime<Utc>>,
    #[schema(required)]
    primary_image: Option<RecentRecipeImage>,
    #[schema(required)]
    created_by: Option<RecentRecipeCreator>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct RecentRecipeCreator {
    id: i32,
    name: String,
    avatar_url: String,
}

#[utoipa::path(
    get,
    path = "/api/v1/recipes/recently_viewed",
    operation_id = "RecipeRecentlyViewed",
    responses((status = 200, description = "Successful response.", body = Vec<RecentlyViewedRecipe>)),
)]
pub async fn recently_viewed_view(
    State(state): State<AppState>,
    user: User,
    team: Team,
    db: Db,
) -> Result<Json<Vec<RecentlyViewedRecipe>>, ApiError> {
    let storage_url = &state.config.storage_url;
    let recipes = recently_viewed_recipes()
        .params(
            &db,
            &RecentlyViewedRecipesParams {
                user_id: user.id,
                team_id: team.id,
            },
        )
        .all()
        .await?
        .into_iter()
        .map(|row| RecentlyViewedRecipe {
            id: row.id,
            name: row.name,
            author: row.author,
            archived_at: row.archived_at,
            // NOT NULL columns, only optional because of the LEFT JOIN.
            primary_image: row
                .image_id
                .zip(row.image_key)
                .map(|(id, key)| RecentRecipeImage {
                    id,
                    url: public_url(storage_url, &key),
                    background_url: row.image_background_url,
                }),
        })
        .collect();
    Ok(Json(recipes))
}

#[utoipa::path(
    get,
    path = "/api/v1/recipes/recently_created",
    operation_id = "RecipeRecentlyCreated",
    responses((status = 200, description = "Successful response.", body = Vec<RecentlyCreatedRecipe>)),
)]
pub async fn recently_created_view(
    State(state): State<AppState>,
    team: Team,
    db: Db,
) -> Result<Json<Vec<RecentlyCreatedRecipe>>, ApiError> {
    let storage_url = &state.config.storage_url;
    let recipes = recently_created_recipes()
        .bind(&db, &team.id)
        .all()
        .await?
        .into_iter()
        .map(|row| RecentlyCreatedRecipe {
            id: row.id,
            name: row.name,
            author: row.author,
            archived_at: row.archived_at,
            // NOT NULL columns, only optional because of the LEFT JOINs.
            primary_image: row
                .image_id
                .zip(row.image_key)
                .map(|(id, key)| RecentRecipeImage {
                    id,
                    url: unescaped_url(storage_url, &key),
                    background_url: row.image_background_url,
                }),
            created_by: row
                .created_by_id
                .zip(row.created_by_email)
                .map(|(id, email)| {
                    RecentRecipeCreator {
                        id,
                        avatar_url: match &row.created_by_profile_key {
                            Some(key) => unescaped_url(storage_url, key),
                            None => avatar_url(storage_url, &email, None),
                        },
                        // COALESCE(name, email): an empty name stays empty.
                        name: row.created_by_name.unwrap_or(email),
                    }
                }),
        })
        .collect();
    Ok(Json(recipes))
}

/// Django's query builds these URLs in SQL by appending the key, without
/// escaping it like `public_url` does. `Url` gives a bare host a `/` path.
fn unescaped_url(storage_url: &Url, key: &str) -> String {
    format!("{storage_url}{key}")
}

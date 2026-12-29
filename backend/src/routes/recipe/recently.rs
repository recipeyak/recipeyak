//! Port of `recipeyak.api.recipe_recently_viewed_view`.
//!
//! GET /api/v1/recipes/recently_viewed

use axum::extract::State;
use chrono::{DateTime, Utc};
use cornucopia::client::Params as _;
use cornucopia::queries::recently::{RecentlyViewedRecipesParams, recently_viewed_recipes};
use serde::Serialize;
use utoipa::ToSchema;

use crate::AppState;
use crate::db::Db;
use crate::error::ApiError;
use crate::extract::Json;
use crate::extract::team::Team;
use crate::extract::user::User;
use crate::urls::public_url;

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

//! Sections check access like `has_recipe_access`: the user must be an
//! active member of the recipe's team, which needn't be the selected one.
//! Recipes on another team are a 403 rather than a 404.

mod create;
mod delete;
mod update;

use cornucopia::client::Params as _;
use cornucopia::queries::section::Section as SectionRow;
use cornucopia::queries::team::{IsActiveMemberParams, is_active_member};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::AppState;
use crate::db::Tx;
use crate::error::ApiError;
use crate::serializers::recipe::Section;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(create::create_view))
        .routes(routes!(update::update_view, delete::delete_view))
}

/// `has_recipe_access`, rejecting with `denied` when it's false.
async fn check_access(
    tx: &Tx<'_>,
    team_id: Option<i32>,
    user_id: i32,
    denied: ApiError,
) -> Result<(), ApiError> {
    let team_id = team_id.ok_or_else(|| ApiError::internal("Recipe must have a team"))?;
    let is_member = is_active_member()
        .params(tx, &IsActiveMemberParams { team_id, user_id })
        .one()
        .await?;
    if is_member { Ok(()) } else { Err(denied) }
}

fn no_access() -> ApiError {
    ApiError::forbidden("no_access", "No access to recipe")
}

/// `serialize_section`
fn serialize(section: SectionRow) -> Section {
    Section {
        id: section.id,
        title: section.title,
        position: section.position,
    }
}

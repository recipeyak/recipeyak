mod create;
mod delete;
mod update;

use cornucopia::queries::step::Step as StepRow;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::AppState;
use crate::serializers::recipe::Step;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(create::create_view))
        .routes(routes!(update::update_view, delete::delete_view))
}

/// `serialize_step`
fn serialize(step: StepRow) -> Step {
    Step {
        id: step.id,
        text: step.text,
        position: step.position,
    }
}

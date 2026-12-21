mod create;
mod delete;
mod update;

use cornucopia::queries::ingredient::Ingredient as IngredientRow;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::AppState;
use crate::serializers::recipe::Ingredient;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(create::create_view))
        .routes(routes!(update::update_view, delete::delete_view))
}

/// `ingredient_to_text`, for the recipe's change log.
fn to_text(ingredient: &IngredientRow) -> String {
    let mut text = format!("{} {}", ingredient.quantity, ingredient.name);
    if !ingredient.description.is_empty() {
        text.push_str(", ");
        text.push_str(&ingredient.description);
    }
    if ingredient.optional {
        text.push_str(" [optional]");
    }
    text
}

/// `serialize_ingredient`
fn serialize(ingredient: IngredientRow) -> Ingredient {
    Ingredient {
        id: ingredient.id,
        quantity: ingredient.quantity,
        name: ingredient.name,
        description: ingredient.description,
        position: ingredient.position,
        optional: ingredient.optional,
    }
}

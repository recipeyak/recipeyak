//! Port of `recipeyak.api.shoppinglist_retrieve_view`: the combined
//! ingredients of the recipes scheduled on the pinned calendar in a date
//! range.
//!
//! GET /api/v1/shoppinglist/?start=YYYY-MM-DD&end=YYYY-MM-DD

use chrono::NaiveDate;
use cornucopia::client::Params as _;
use cornucopia::queries::shopping_list::{
    ShoppingListIngredients, ShoppingListRecipesParams, insert_shopping_list,
    shopping_list_ingredients, shopping_list_recipes,
};
use indexmap::IndexMap;
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::AppState;
use crate::db::Db;
use crate::error::ApiError;
use crate::extract::calendar::Calendar;
use crate::extract::{Json, Params};
use crate::ingredients::category::category;
use crate::ingredients::combine::{Ingredient, combine_ingredients};
use crate::ingredients::quantity::{Unit, fmt_decimal};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(retrieve_view))
}

#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct ShoppinglistRetrieveParams {
    start: NaiveDate,
    end: NaiveDate,
}

#[derive(Serialize, ToSchema)]
pub struct ShoppingList {
    // By name, in the order the ingredients first appear.
    #[schema(value_type = std::collections::HashMap<String, ShoppingListIngredient>)]
    ingredients: IndexMap<String, ShoppingListIngredient>,
    recipes: Vec<ShoppingListRecipe>,
}

#[derive(Serialize, ToSchema)]
struct ShoppingListIngredient {
    quantities: Vec<ShoppingListQuantity>,
    #[schema(required)]
    category: Option<&'static str>,
}

#[derive(Serialize, ToSchema)]
struct ShoppingListQuantity {
    quantity: String,
    unit: Unit,
    #[schema(required)]
    unknown_unit: Option<String>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct ShoppingListRecipe {
    scheduled_recipe_id: i32,
    recipe_id: i32,
    recipe_name: String,
}

#[utoipa::path(
    get,
    path = "/api/v1/shoppinglist/",
    operation_id = "ShoppinglistRetrieve",
    params(ShoppinglistRetrieveParams),
    responses((status = 200, description = "Successful response.", body = ShoppingList)),
)]
pub async fn retrieve_view(
    Params(ShoppinglistRetrieveParams { start, end }): Params<ShoppinglistRetrieveParams>,
    calendar: Calendar,
    db: Db,
) -> Result<Json<ShoppingList>, ApiError> {
    let scheduled = shopping_list_recipes()
        .params(
            &db,
            &ShoppingListRecipesParams {
                team_id: calendar.team_id,
                calendar_id: calendar.id,
                start,
                end,
            },
        )
        .all()
        .await?;
    let recipe_ids: Vec<i32> = scheduled.iter().map(|s| s.recipe_id).collect();
    let mut ingredients_by_recipe: FxHashMap<i32, Vec<ShoppingListIngredients>> =
        FxHashMap::default();
    for row in shopping_list_ingredients()
        .bind(&db, &recipe_ids)
        .all()
        .await?
    {
        ingredients_by_recipe
            .entry(row.recipe_id)
            .or_default()
            .push(row);
    }

    // A recipe scheduled twice keeps its first place but the later schedule's
    // id, like Django's dict, and its ingredients count twice.
    let mut recipes: IndexMap<i32, ShoppingListRecipe> = IndexMap::new();
    let mut ingredients: Vec<Ingredient> = Vec::new();
    for s in &scheduled {
        if let Some(rows) = ingredients_by_recipe.get(&s.recipe_id) {
            ingredients.extend(rows.iter().map(|row| Ingredient {
                quantity: &row.quantity,
                name: &row.name,
            }));
        }
        recipes.insert(
            s.recipe_id,
            ShoppingListRecipe {
                scheduled_recipe_id: s.id,
                recipe_id: s.recipe_id,
                recipe_name: s.recipe_name.clone(),
            },
        );
    }

    let combined = combine_ingredients(&ingredients).map_err(|units| {
        // Django 500s too, from the same IncompatibleUnitError.
        ApiError::internal(format!("can't add {:?} and {:?}", units.0, units.1))
    })?;
    let ingredients: IndexMap<String, ShoppingListIngredient> = combined
        .into_iter()
        .map(|(name, quantities)| {
            let entry = ShoppingListIngredient {
                quantities: quantities
                    .into_iter()
                    .map(|q| ShoppingListQuantity {
                        quantity: fmt_decimal(q.quantity),
                        unit: q.unit,
                        unknown_unit: q.unknown_unit,
                    })
                    .collect(),
                category: Some(category(&name)),
            };
            (name, entry)
        })
        .collect();

    insert_shopping_list()
        .bind(&db, &serde_json::to_string(&ingredients)?)
        .await?;

    Ok(Json(ShoppingList {
        ingredients,
        recipes: recipes.into_values().collect(),
    }))
}

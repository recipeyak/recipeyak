//! `RecipeChange`, a log of edits to a recipe's fields, ingredients, steps
//! and sections. Nothing reads it yet.

use cornucopia::client::GenericClient;
use cornucopia::client::Params as _;
use cornucopia::queries::recipe::{InsertRecipeChangesParams, insert_recipe_changes};
use tokio_postgres::Error;

/// `ChangeType`
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ChangeType {
    Name,
    Author,
    Source,
    Servings,
    Time,
    StepCreate,
    StepUpdate,
    StepDelete,
    IngredientCreate,
    IngredientUpdate,
    IngredientDelete,
    SectionCreate,
    SectionUpdate,
    SectionDelete,
}

impl ChangeType {
    fn as_str(self) -> &'static str {
        match self {
            ChangeType::Name => "NAME",
            ChangeType::Author => "AUTHOR",
            ChangeType::Source => "SOURCE",
            ChangeType::Servings => "SERVINGS",
            ChangeType::Time => "TIME",
            ChangeType::StepCreate => "STEP_CREATE",
            ChangeType::StepUpdate => "STEP_UPDATE",
            ChangeType::StepDelete => "STEP_DELETE",
            ChangeType::IngredientCreate => "INGREDIENT_CREATE",
            ChangeType::IngredientUpdate => "INGREDIENT_UPDATE",
            ChangeType::IngredientDelete => "INGREDIENT_DELETE",
            ChangeType::SectionCreate => "SECTION_CREATE",
            ChangeType::SectionUpdate => "SECTION_UPDATE",
            ChangeType::SectionDelete => "SECTION_DELETE",
        }
    }
}

pub struct RecipeChange {
    pub before: String,
    pub after: String,
    pub change_type: ChangeType,
}

/// `RecipeChange.objects.bulk_create`
pub async fn record_changes(
    db: &impl GenericClient,
    recipe_id: i32,
    actor_id: i32,
    changes: &[RecipeChange],
) -> Result<(), Error> {
    if changes.is_empty() {
        return Ok(());
    }
    let befores: Vec<&str> = changes.iter().map(|c| c.before.as_str()).collect();
    let afters: Vec<&str> = changes.iter().map(|c| c.after.as_str()).collect();
    let change_types: Vec<&str> = changes.iter().map(|c| c.change_type.as_str()).collect();
    insert_recipe_changes()
        .params(
            db,
            &InsertRecipeChangesParams {
                recipe_id,
                actor_id,
                befores: &befores,
                afters: &afters,
                change_types: &change_types,
            },
        )
        .await?;
    Ok(())
}

/// `RecipeChange.objects.create`
pub async fn record_change(
    db: &impl GenericClient,
    recipe_id: i32,
    actor_id: i32,
    change_type: ChangeType,
    before: impl Into<String>,
    after: impl Into<String>,
) -> Result<(), Error> {
    record_changes(
        db,
        recipe_id,
        actor_id,
        &[RecipeChange {
            before: before.into(),
            after: after.into(),
            change_type,
        }],
    )
    .await
}

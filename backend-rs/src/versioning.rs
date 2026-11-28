//! Port of `recipeyak.versioning`: snapshots of a recipe or note, which the
//! recipe's `versions` and the note history are read from.
//!
//! Call these after writing the change, in the same transaction, so a
//! snapshot is never missing for a change or recorded for one that rolled
//! back.

use chrono::{DateTime, Utc};
use cornucopia::client::GenericClient;
use cornucopia::client::Params as _;
use cornucopia::queries::versioning::{
    InsertIngredientVersionsParams, InsertNoteVersionParams, InsertRecipeVersionParams,
    InsertSectionVersionsParams, InsertStepVersionsParams, insert_ingredient_versions,
    insert_note_version, insert_recipe_version, insert_section_versions, insert_step_versions,
};
use tokio_postgres::Error;

/// `save_recipe_version`: the recipe's fields and its current ingredients,
/// sections and steps. `created` defaults to now.
pub async fn save_recipe_version(
    db: &impl GenericClient,
    recipe_id: i32,
    actor_id: Option<i32>,
    created: Option<DateTime<Utc>>,
) -> Result<(), Error> {
    let recipe_historical_id = insert_recipe_version()
        .params(
            db,
            &InsertRecipeVersionParams {
                actor_id,
                created,
                recipe_id,
            },
        )
        .one()
        .await?;
    insert_ingredient_versions()
        .params(
            db,
            &InsertIngredientVersionsParams {
                recipe_historical_id,
                recipe_id,
            },
        )
        .await?;
    insert_section_versions()
        .params(
            db,
            &InsertSectionVersionsParams {
                recipe_historical_id,
                recipe_id,
            },
        )
        .await?;
    insert_step_versions()
        .params(
            db,
            &InsertStepVersionsParams {
                recipe_historical_id,
                recipe_id,
            },
        )
        .await?;
    Ok(())
}

/// `save_note_version`: the note's text and the ids of its uploads.
pub async fn save_note_version(
    db: &impl GenericClient,
    note_id: i32,
    actor_id: i32,
) -> Result<(), Error> {
    insert_note_version()
        .params(db, &InsertNoteVersionParams { actor_id, note_id })
        .one()
        .await?;
    Ok(())
}

//! Response types used by more than one route, or by realtime messages.
//! Types used by a single route stay in that route's module.

pub mod note;
pub mod recipe;
pub mod scheduled_recipe;
pub mod user;

pub use scheduled_recipe::ScheduledRecipe;

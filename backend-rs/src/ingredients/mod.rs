//! Ingredient text handling ported from Django: quantities and units,
//! singular names, store departments, and combining them for the shopping
//! list.

pub mod category;
mod category_data;
pub mod combine;
pub mod inflect;
mod inflect_data;
pub mod quantity;

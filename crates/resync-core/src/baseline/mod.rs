//! The baseline of a two-way pair: what both folders held alike after the last sync. Against it the diff
//! tells which side changed - «deleted on the left» from «created on the right». Kept in the app's data,
//! one file per profile; without one the sync goes as the first one, which deletes nothing.

mod model;
mod store;

pub use model::{BaseDir, BaseEntry, BaseFile, Baseline};
pub use store::{BaselineStore, FORMAT_VERSION};

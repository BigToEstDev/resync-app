//! The folders that are not synced. Two lists: the global one of the settings - absolute paths, for every
//! profile - and the one of a profile - paths from the root of its pair, on both sides. A folder in
//! either is shown in the diff but not looked into, and nothing is done to it on either side.

mod error;
mod list;
mod pair;
mod side;

pub use error::FilterError;
pub use list::{add_global, add_to_pair, global_inside, remove};
pub use pair::{PairFiltered, check_pair};
pub use side::SideFilter;

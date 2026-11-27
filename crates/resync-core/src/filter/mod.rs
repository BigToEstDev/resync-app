//! What is not synced. Two filters ([`FilterRules`]): the global one of the settings - absolute paths, for
//! every profile - and the one of a profile - paths from the root of its pair, on both sides. What either
//! holds is shown in the diff - a folder not looked into - and nothing is done to it on either side.

mod edit;
mod error;
mod list;
mod mask;
mod migration;
mod node;
mod pair;
mod rules;
mod side;

pub use edit::{RuleKind, add_global_rule, add_pair_rule, global_in_pair, remove_rule};
pub use error::FilterError;
pub use list::{PathKind, add_global, add_scanned, add_to_pair, global_inside, remove};
pub use mask::{Mask, add_mask, check_mask, remove_mask};
pub(crate) use migration::folders_to_rules;
pub use node::add_node;
pub use pair::{PairFiltered, check_pair};
pub use rules::FilterRules;
pub use side::SideFilter;

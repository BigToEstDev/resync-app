//! The diff of a pair of folders: scan both, compare the files, build the tree of the result - the plan
//! of the sync and what the UI shows.

mod build;
mod compare;
mod error;
mod merge;
mod node;
mod scan;
mod tree;

pub use build::build;
pub use compare::{Comparer, DST_SHIFT, TIME_TOLERANCE, TimeSizeComparer};
pub use error::DiffError;
pub use node::{Action, ChangeCounts, DiffNode, FileMeta, NodeId, NodeKind, SkipReason};
pub use tree::{DiffTree, Roots};

#[cfg(test)]
mod tests;

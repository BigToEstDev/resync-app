//! Sync profiles: what a tab of the app is. Each one is kept in its own file; the rules on the set of
//! them (unique names, how many) are in `Profiles`.

mod error;
mod fs_store;
mod model;
mod name;
mod order;
mod profiles;
mod store;
mod sync_pair;

pub use error::ProfileError;
pub use fs_store::FsProfileStore;
pub use model::{Profile, ProfileId};
pub use name::{MAX_NAME_CHARS, ProfileName};
pub use order::arrange;
pub use profiles::{MAX_PROFILES, Profiles};
pub use store::ProfileStore;
pub use sync_pair::{SyncDirection, SyncPair};

//! Whether a file of the source and the file of the same name in the destination are the same.

use std::time::Duration;

use super::FileMeta;

/// How two files are compared. Only «time + size» now; other ways (the content, the size only) can be
/// added as other implementations.
pub trait Comparer: Send + Sync {
    fn is_same(&self, source: &FileMeta, destination: &FileMeta) -> bool;
}

/// The precision of the modification time on FAT / exFAT.
pub const TIME_TOLERANCE: Duration = Duration::from_secs(2);

/// FAT / exFAT keep the local time: after a daylight saving change every file is an hour off.
pub const DST_SHIFT: Duration = Duration::from_secs(60 * 60);

/// The same size and the same modification time - within [`TIME_TOLERANCE`], or exactly
/// [`DST_SHIFT`] off within it. A time that cannot be read is never the same.
#[derive(Debug, Clone, Copy, Default)]
pub struct TimeSizeComparer;

impl Comparer for TimeSizeComparer {
    fn is_same(&self, source: &FileMeta, destination: &FileMeta) -> bool {
        if source.size != destination.size {
            return false;
        }
        let (Some(a), Some(b)) = (source.modified, destination.modified) else {
            return false;
        };
        let delta = a.duration_since(b).unwrap_or_else(|e| e.duration());
        delta <= TIME_TOLERANCE || delta.abs_diff(DST_SHIFT) <= TIME_TOLERANCE
    }
}

#[cfg(test)]
mod tests {
    use std::time::SystemTime;

    use super::*;

    fn meta(size: u64, secs: u64) -> FileMeta {
        FileMeta {
            size,
            modified: Some(SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000 + secs)),
        }
    }

    fn same(a: FileMeta, b: FileMeta) -> bool {
        TimeSizeComparer.is_same(&a, &b)
    }

    #[test]
    fn the_same_size_and_time_is_the_same() {
        assert!(same(meta(10, 0), meta(10, 0)));
    }

    #[test]
    fn another_size_is_another_file() {
        assert!(!same(meta(10, 0), meta(11, 0)));
    }

    #[test]
    fn the_time_is_compared_within_two_seconds_either_way() {
        assert!(same(meta(10, 0), meta(10, 2)));
        assert!(same(meta(10, 2), meta(10, 0)));
        assert!(!same(meta(10, 0), meta(10, 3)));
    }

    #[test]
    fn an_hour_off_is_a_daylight_saving_change() {
        assert!(same(meta(10, 3600), meta(10, 0)));
        assert!(same(meta(10, 0), meta(10, 3602)));
        assert!(!same(meta(10, 0), meta(10, 3603)));
        assert!(!same(meta(10, 0), meta(10, 1800)));
    }

    #[test]
    fn an_hour_off_with_another_size_is_another_file() {
        assert!(!same(meta(10, 3600), meta(11, 0)));
    }

    #[test]
    fn an_unknown_time_is_never_the_same() {
        let unknown = FileMeta {
            size: 10,
            modified: None,
        };
        assert!(!same(unknown, meta(10, 0)));
    }
}

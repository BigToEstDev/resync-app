//! Doing a sync: the plan of the included nodes, step by step, with progress and cancel.

use std::collections::HashSet;
use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};

use serde::Serialize;

use super::check::{Stage, is_as_seen, outdated};
use super::copy::{CHUNK_SIZE, CopyError, copy_file};
use super::order::{Op, Plan, Step, Totals};
use super::{Disposer, Selection, SyncError};
use crate::cancel::CancelToken;
use crate::diff::{Action, DiffTree, NodeId};
use crate::profile::{NotReady, folder};

/// How far a sync is, shared with the thread that reports it; read with [`Self::snapshot`].
#[derive(Debug, Default)]
pub struct SyncProgress {
    items_done: AtomicU64,
    items_total: AtomicU64,
    bytes_done: AtomicU64,
    bytes_total: AtomicU64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressSnapshot {
    /// The changed nodes done or failed, of all to do.
    pub items_done: u64,
    pub items_total: u64,
    pub bytes_done: u64,
    pub bytes_total: u64,
}

impl SyncProgress {
    pub fn snapshot(&self) -> ProgressSnapshot {
        ProgressSnapshot {
            items_done: self.items_done.load(Ordering::Relaxed),
            items_total: self.items_total.load(Ordering::Relaxed),
            bytes_done: self.bytes_done.load(Ordering::Relaxed),
            bytes_total: self.bytes_total.load(Ordering::Relaxed),
        }
    }

    fn start(&self, totals: Totals) {
        self.items_total.store(totals.items, Ordering::Relaxed);
        self.bytes_total.store(totals.bytes, Ordering::Relaxed);
    }

    fn add(&self, items: u64, bytes: u64) {
        self.items_done.fetch_add(items, Ordering::Relaxed);
        self.bytes_done.fetch_add(bytes, Ordering::Relaxed);
    }
}

/// How a sync ended: it goes on past a node that fails.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncReport {
    /// The changed nodes done.
    pub done: u64,
    pub failures: Vec<SyncFailure>,
    /// Stopped by the user: what was done stays done.
    pub cancelled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncFailure {
    /// From the root of the pair, as the UI shows it.
    pub path: String,
    #[serde(flatten)]
    pub reason: FailureReason,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum FailureReason {
    /// The file or folder is not what the diff saw any more: left as it is.
    Changed,
    /// The system's message.
    Io { message: String },
}

/// A sync done - all of it or a part: what it reports, and which nodes it did.
#[derive(Debug, Clone, Default)]
pub struct Synced {
    pub report: SyncReport,
    pub done: DoneNodes,
}

/// The nodes whose own action the sync did; a folder removed whole is all it held.
#[derive(Debug, Clone, Default)]
pub struct DoneNodes(HashSet<NodeId>);

impl DoneNodes {
    pub fn contains(&self, id: NodeId) -> bool {
        self.0.contains(&id)
    }
}

/// Syncs the included nodes of a diff - see [`sync_with`] - and tells how it went.
pub fn sync(
    tree: &DiffTree,
    selection: &Selection,
    disposer: &dyn Disposer,
    cancel: &CancelToken,
    progress: &SyncProgress,
) -> Result<SyncReport, SyncError> {
    sync_with(tree, selection, disposer, cancel, progress).map(|synced| synced.report)
}

/// Syncs the included nodes of a diff, each on the side of its action. First checks that the disk is
/// still as the diff saw it - if not, nothing is done: [`SyncError::Outdated`]. Nothing is created but
/// what the diff adds: the folders are there, the caller checked the profile
/// ([`crate::profile::check_ready`]).
pub fn sync_with(
    tree: &DiffTree,
    selection: &Selection,
    disposer: &dyn Disposer,
    cancel: &CancelToken,
    progress: &SyncProgress,
) -> Result<Synced, SyncError> {
    let plan = Plan::new(tree, selection);
    progress.start(plan.totals());
    let cancelled = || Synced {
        report: SyncReport {
            cancelled: true,
            ..SyncReport::default()
        },
        done: DoneNodes::default(),
    };

    match outdated(tree, &plan, cancel) {
        None => return Ok(cancelled()),
        Some(0) => {}
        Some(changed) => return Err(SyncError::Outdated { changed }),
    }
    if plan.is_empty() {
        return Ok(Synced::default());
    }
    // Gone since the diff (a drive taken out): nothing is created in its place
    let roots = tree.roots();
    folder(
        &roots.source,
        NotReady::SourceMissing,
        NotReady::SourceNotFolder,
    )?;
    folder(
        &roots.destination,
        NotReady::DestinationMissing,
        NotReady::DestinationNotFolder,
    )?;
    let mut run = Run {
        tree,
        disposer,
        cancel,
        progress,
        report: SyncReport::default(),
        failed: HashSet::new(),
        done: DoneNodes::default(),
        buffer: vec![0; CHUNK_SIZE],
    };
    run.all(&plan);
    Ok(Synced {
        report: run.report,
        done: run.done,
    })
}

struct Run<'a> {
    tree: &'a DiffTree,
    /// Takes away the deleted and the replaced.
    disposer: &'a dyn Disposer,
    cancel: &'a CancelToken,
    progress: &'a SyncProgress,
    report: SyncReport,
    /// The nodes that failed: what depends on them is not tried.
    failed: HashSet<NodeId>,
    done: DoneNodes,
    buffer: Vec<u8>,
}

/// A step that could not be done.
enum Outcome {
    Done,
    Failed(FailureReason),
    Cancelled,
}

impl Run<'_> {
    fn all(&mut self, plan: &Plan) {
        for (steps, stage) in [
            (&plan.removals, Stage::Before),
            (&plan.additions, Stage::AfterRemovals),
        ] {
            for step in steps {
                if self.cancel.is_cancelled() {
                    self.report.cancelled = true;
                    return;
                }
                if self.depends_on_failed(step.node) {
                    // Its own failure is reported already
                    self.failed.insert(step.node);
                    self.progress.add(step.items, step.bytes);
                    continue;
                }
                match self.step(step, stage) {
                    Outcome::Done => {
                        self.report.done += step.items;
                        self.mark_done(step);
                    }
                    Outcome::Failed(reason) => self.fail(step.node, reason),
                    Outcome::Cancelled => {
                        self.report.cancelled = true;
                        return;
                    }
                }
            }
        }
    }

    /// The removal of what an update replaces is half of it: the update is done with its addition.
    fn mark_done(&mut self, step: &Step) {
        let half = step.op == Op::Remove
            && self
                .tree
                .node(step.node)
                .is_some_and(|node| matches!(node.action, Action::Update { .. }));
        if !half {
            self.done.0.insert(step.node);
        }
    }

    /// The node or the folder it goes into failed before.
    fn depends_on_failed(&self, id: NodeId) -> bool {
        self.failed.contains(&id)
            || self
                .tree
                .node(id)
                .and_then(|node| node.parent)
                .is_some_and(|parent| self.failed.contains(&parent))
    }

    fn step(&mut self, step: &Step, stage: Stage) -> Outcome {
        if !is_as_seen(self.tree, step.node, stage) {
            self.progress.add(step.items, step.bytes);
            return Outcome::Failed(FailureReason::Changed);
        }
        let roots = self.tree.roots();
        let Some(side) = self
            .tree
            .node(step.node)
            .and_then(|node| node.action.side())
        else {
            return Outcome::Failed(FailureReason::Changed);
        };
        let (Some(source), Some(target), Some(relative)) = (
            self.tree.path_in(roots.of(side.other()), step.node),
            self.tree.path_in(roots.of(side), step.node),
            self.tree.relative_path(step.node),
        ) else {
            return Outcome::Failed(FailureReason::Changed);
        };
        let disposer = self.disposer;

        let result = match step.op {
            Op::Remove => disposer
                .dispose(side, &target, &relative)
                .map_err(CopyError::Io),
            Op::CreateFolder => fs::create_dir(&target).map_err(CopyError::Io),
            Op::Copy => {
                let mut copied = 0;
                let progress = self.progress;
                let result = copy_file(
                    &source,
                    &target,
                    &mut self.buffer,
                    self.cancel,
                    &mut |n| {
                        copied += n;
                        progress.add(0, n);
                    },
                    &mut || disposer.before_replace(side, &target, &relative),
                );
                // A failed file still moves the bar to its end
                if result.is_err() {
                    progress.add(0, step.bytes.saturating_sub(copied));
                }
                result
            }
        };
        match result {
            Ok(()) => {
                let bytes = if step.op == Op::Copy { 0 } else { step.bytes };
                self.progress.add(step.items, bytes);
                Outcome::Done
            }
            Err(CopyError::Cancelled) => Outcome::Cancelled,
            Err(CopyError::Io(error)) => {
                self.progress.add(step.items, 0);
                Outcome::Failed(FailureReason::Io {
                    message: error.to_string(),
                })
            }
        }
    }

    fn fail(&mut self, id: NodeId, reason: FailureReason) {
        self.failed.insert(id);
        let path = self
            .tree
            .relative_path(id)
            .map(|path| path.display().to_string())
            .unwrap_or_default();
        self.report.failures.push(SyncFailure { path, reason });
    }
}

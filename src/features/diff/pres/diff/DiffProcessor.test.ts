import { describe, expect, it } from "vitest";

import { MemorySyncActivity } from "@/core/activity/SyncActivity";
import { MemoryChanges } from "@/core/changes/Changes";
import type { ErrorLog } from "@/core/log/ErrorLog";

import { MemoryDiffViewStore } from "../../data/MemoryDiffViewStore";
import { DiffFailure } from "../../domain/DiffFailure";
import {
  NO_CHANGES,
  type CheckState,
  type DiffDirection,
  type DiffNode,
  type DiffReady,
  type Resolved,
  type Side,
  type Toggled,
} from "../../domain/DiffNode";
import type { DiffRepository } from "../../domain/DiffRepository";
import type { DiffViewStore } from "../../domain/DiffViewStore";
import type { SyncProgress, SyncReport } from "../../domain/SyncReport";
import type { SyncRepository } from "../../domain/SyncRepository";
import { DiffProcessor } from "./DiffProcessor";

const PROFILE = "p1";

function node(id: number, name: string, check: CheckState | null = "included"): DiffNode {
  return {
    id,
    name,
    kind: "folder",
    action: { type: "unchanged" },
    source: null,
    destination: null,
    changes: counts(1),
    included: counts(1),
    hasChildren: true,
    check,
    conflict: null,
  };
}

const TOTALS = { items: 3, bytes: 30 };

function counts(add: number, del = 0) {
  return { ...NO_CHANGES, add, delete: del, toDestination: add + del };
}
const NONE = counts(0);

/** A build waits for `finish` / `fail`; the progress is sent by `progress`. Keeps the finished diff. */
class FakeRepository implements DiffRepository {
  kept: DiffReady | null = null;
  cancelled: string[] = [];
  childrenAsked: { nodeId: number; withUnchanged: boolean }[] = [];
  childrenFailure: DiffFailure | null = null;
  /** What `children` gives, by folder; a folder not here has one child `a` (1). */
  tree = new Map<number, DiffNode[]>();
  toggles: { run: number; nodeId: number }[] = [];
  toggled: Toggled = { nodes: [], totals: TOTALS };
  added: { run: number; nodeId: number }[] = [];
  addFailure: unknown = null;
  resolves: { run: number; nodeId: number; winner: Side | null }[] = [];
  resolved: Resolved = { node: node(2, "both.txt"), nodes: [], totals: TOTALS };
  resolveFailure: unknown = null;
  /** Set - a choice waits for it. */
  resolveGate: Promise<void> | null = null;
  private nextRun = 1;
  private onProgress: (scanned: number) => void = () => {};
  private settle: { resolve: (ready: DiffReady) => void; reject: (e: unknown) => void } | null =
    null;

  build = (_id: string, onProgress: (scanned: number) => void) => {
    this.onProgress = onProgress;
    return new Promise<DiffReady>((resolve, reject) => {
      this.settle = { resolve, reject };
    });
  };

  current = async () => this.kept;

  children = async (_id: string, nodeId: number, withUnchanged: boolean) => {
    this.childrenAsked.push({ nodeId, withUnchanged });
    if (this.childrenFailure) throw this.childrenFailure;
    return this.tree.get(nodeId) ?? [node(1, "a")];
  };

  toggle = async (_id: string, run: number, nodeId: number) => {
    this.toggles.push({ run, nodeId });
    return this.toggled;
  };

  resolve = async (_id: string, run: number, nodeId: number, winner: Side | null) => {
    this.resolves.push({ run, nodeId, winner });
    if (this.resolveGate) await this.resolveGate;
    if (this.resolveFailure) throw this.resolveFailure;
    return this.resolved;
  };

  addToFilter = async (_id: string, run: number, nodeId: number) => {
    this.added.push({ run, nodeId });
    if (this.addFailure) throw this.addFailure;
    this.kept = null;
  };

  cancel = async (id: string) => {
    this.cancelled.push(id);
    this.kept = null;
  };

  forgotten: string[] = [];
  forgetFailure: unknown = null;
  forgetLastSync = async (id: string) => {
    this.forgotten.push(id);
    if (this.forgetFailure) throw this.forgetFailure;
    this.kept = null;
  };

  progress(scanned: number) {
    this.onProgress(scanned);
  }

  finish(root = node(0, ""), totals = TOTALS, direction: DiffDirection = "oneWay") {
    this.kept = { root, totals, run: this.nextRun++, direction };
    this.settle?.resolve(this.kept);
  }

  fail(error: unknown) {
    this.settle?.reject(error);
  }
}

/** A sync waits for `finish` / `fail`; the progress is sent by `progress`. */
class FakeSyncs implements SyncRepository {
  cancelled: string[] = [];
  runs: number[] = [];
  /** Whether each run was confirmed to delete much. */
  confirmed: boolean[] = [];
  /** What `check` answers: the files of a mass deletion, `null` - none; an error - it fails. */
  massDeletion: number | null | DiffFailure = null;
  checked: number[] = [];
  private onProgress: (progress: SyncProgress) => void = () => {};
  private settle: { resolve: (report: SyncReport) => void; reject: (e: unknown) => void } | null =
    null;

  run = (
    _id: string,
    run: number,
    massDeletionConfirmed: boolean,
    onProgress: (progress: SyncProgress) => void,
  ) => {
    this.runs.push(run);
    this.confirmed.push(massDeletionConfirmed);
    this.onProgress = onProgress;
    return new Promise<SyncReport>((resolve, reject) => {
      this.settle = { resolve, reject };
    });
  };

  cancel = async (id: string) => {
    this.cancelled.push(id);
  };

  check = async (_id: string, run: number) => {
    this.checked.push(run);
    if (this.massDeletion instanceof DiffFailure) throw this.massDeletion;
    return this.massDeletion;
  };

  progress(progress: SyncProgress) {
    this.onProgress(progress);
  }

  finish(report: SyncReport) {
    this.settle?.resolve(report);
  }

  fail(error: unknown) {
    this.settle?.reject(error);
  }
}

class RecordingLog implements ErrorLog {
  logged: string[] = [];
  unexpected(where: string) {
    this.logged.push(where);
  }
}

/** A processor whose screen is shown and has asked for the kept diff. */
async function started(
  repository = new FakeRepository(),
  views: DiffViewStore = new MemoryDiffViewStore(),
  log = new RecordingLog(),
  filterChanges = new MemoryChanges(),
) {
  const syncs = new FakeSyncs();
  const activity = new MemorySyncActivity();
  const processor = new DiffProcessor(
    PROFILE,
    repository,
    syncs,
    views,
    activity,
    filterChanges,
    log,
  );
  // The card has both folders, no error
  processor.setBlocked(false);
  processor.container.attach();
  await processor.load();
  return { processor, repository, syncs, activity, views, log };
}

/** Lets the awaited promises go on. */
function settled() {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

async function built(
  processor: DiffProcessor,
  repository: FakeRepository,
  direction: DiffDirection = "oneWay",
) {
  const building = processor.build();
  repository.finish(node(0, ""), TOTALS, direction);
  await building;
}

describe("DiffProcessor", () => {
  it("shows the progress of a build, then the diff", async () => {
    const { processor, repository } = await started();

    const building = processor.build();
    expect(processor.container.state.status).toEqual({ type: "building", scanned: 0 });
    repository.progress(42);
    expect(processor.container.state.status).toEqual({ type: "building", scanned: 42 });
    repository.finish();
    await building;

    expect(processor.container.state.status).toMatchObject({
      type: "ready",
      root: { id: 0 },
      run: 1,
    });
  });

  it("shows why a build failed; logs only the unexpected", async () => {
    const { processor, repository, log } = await started();

    const building = processor.build();
    repository.fail(new DiffFailure("folderUnreadable", "/data"));
    await building;

    expect(processor.container.state.status).toEqual({
      type: "failed",
      kind: "folderUnreadable",
      path: "/data",
    });
    expect(log.logged).toEqual([]);

    const again = processor.build();
    repository.fail(new Error("bridge"));
    await again;
    expect(processor.container.state.status).toMatchObject({ type: "failed", kind: "unexpected" });
    expect(log.logged).toEqual(["diff.build"]);
  });

  it("ignores a build while one is on or the kept diff is asked for", async () => {
    const repository = new FakeRepository();
    const builds: unknown[] = [];
    const build = repository.build;
    repository.build = (id, onProgress) => {
      builds.push(id);
      return build(id, onProgress);
    };
    const processor = new DiffProcessor(
      PROFILE,
      repository,
      new FakeSyncs(),
      new MemoryDiffViewStore(),
      new MemorySyncActivity(),
      new MemoryChanges(),
      new RecordingLog(),
    );
    processor.setBlocked(false);
    processor.container.attach();

    const loading = processor.load();
    void processor.build();
    await loading;
    void processor.build();
    void processor.build();

    expect(builds).toHaveLength(1);
  });

  it("a reset cancels the build and its late result is dropped", async () => {
    const { processor, repository } = await started();

    const building = processor.build();
    await processor.reset();
    repository.progress(10);
    repository.fail(new DiffFailure("cancelled"));
    await building;

    expect(repository.cancelled).toEqual([PROFILE]);
    expect(processor.container.state.status).toEqual({ type: "idle" });
  });

  it("a reset forgets the shown diff", async () => {
    const { processor, repository } = await started();
    await built(processor, repository);

    await processor.reset();

    expect(processor.container.state.status).toEqual({ type: "idle" });
    expect(repository.cancelled).toEqual([PROFILE]);
  });

  it("shows again the diff the core kept, without a scan", async () => {
    const repository = new FakeRepository();
    const views = new MemoryDiffViewStore();
    const first = await started(repository, views);
    await built(first.processor, repository);
    first.processor.stop();

    const { processor } = await started(repository, views);

    expect(processor.container.state.status).toMatchObject({ type: "ready", run: 1 });
    expect(repository.cancelled).toEqual([]);
  });

  it("leaving the tab cancels a build on", async () => {
    const { processor, repository } = await started();

    void processor.build();
    processor.stop();

    expect(repository.cancelled).toEqual([PROFILE]);
  });

  it("a failed ask for the kept diff is logged and shows none", async () => {
    const repository = new FakeRepository();
    repository.current = async () => {
      throw new Error("bridge");
    };
    const { processor, log } = await started(repository);

    expect(processor.container.state.status).toEqual({ type: "idle" });
    expect(log.logged).toEqual(["diff.load"]);
  });

  it("remembers «show all» and how the tree of a build was left", async () => {
    const repository = new FakeRepository();
    const views = new MemoryDiffViewStore();
    const first = await started(repository, views);
    await built(first.processor, repository);
    first.processor.toggleShowAll();
    first.processor.rememberExpanded(1, ["3", "7"]);
    first.processor.rememberScroll(1, 420);

    const { processor } = await started(repository, views);

    expect(processor.container.state.showAll).toBe(true);
    expect(processor.treeView(1)).toEqual({ expanded: ["3", "7"], scrollTop: 420 });
  });

  it("a new build opens its tree closed, at the top", async () => {
    const { processor, repository } = await started();
    await built(processor, repository);
    processor.rememberExpanded(1, ["3"]);
    processor.rememberScroll(1, 100);

    await built(processor, repository);

    expect(processor.treeView(2)).toEqual({ expanded: [], scrollTop: 0 });
    // A late report of the old tree changes nothing
    processor.rememberExpanded(1, ["9"]);
    expect(processor.treeView(2)).toEqual({ expanded: [], scrollTop: 0 });
  });

  it("asks for the unchanged children only when all are shown", async () => {
    const { processor, repository } = await started();

    await processor.children(0);
    processor.toggleShowAll();
    await processor.children(5);

    expect(repository.childrenAsked).toEqual([
      { nodeId: 0, withUnchanged: false },
      { nodeId: 5, withUnchanged: true },
    ]);
  });

  it("a folder of a forgotten diff is empty, without a log", async () => {
    const { processor, repository, log } = await started();
    repository.childrenFailure = new DiffFailure("diffNotReady");

    expect(await processor.children(0)).toEqual([]);
    expect(log.logged).toEqual([]);
  });

  it("a toggle takes the core's counts; inside - none when excluded, all once included", async () => {
    const { processor, repository } = await started();
    await built(processor, repository);
    repository.tree.set(0, [node(1, "docs")]);
    repository.tree.set(1, [node(2, "sub")]);
    await processor.children(0);
    await processor.children(1);

    repository.toggled = {
      nodes: [
        { id: 1, check: "excluded", included: NONE },
        { id: 0, check: "partial", included: counts(2, 1) },
      ],
      totals: { items: 3, bytes: 30 },
    };
    await processor.toggle(1);
    expect(processor.container.state.included).toMatchObject({ 0: counts(2, 1), 1: NONE, 2: NONE });

    repository.toggled = {
      nodes: [
        { id: 1, check: "included", included: counts(1) },
        { id: 0, check: "included", included: counts(4, 1) },
      ],
      totals: TOTALS,
    };
    await processor.toggle(1);
    // The node inside gets all its counts back - as it came with its folder
    expect(processor.container.state.included).toMatchObject({
      0: counts(4, 1),
      1: counts(1),
      2: counts(1),
    });
  });

  it("a toggle takes the core's checkboxes, the nodes inside take the node's", async () => {
    const { processor, repository } = await started();
    await built(processor, repository);
    repository.tree.set(0, [node(1, "docs")]);
    repository.tree.set(1, [node(2, "a.txt"), node(3, "same.txt", null)]);
    await processor.children(0);
    await processor.children(1);
    repository.toggled = {
      nodes: [
        { id: 1, check: "excluded", included: NONE },
        { id: 0, check: "partial", included: counts(1) },
      ],
      totals: { items: 1, bytes: 10 },
    };

    await processor.toggle(1);

    expect(repository.toggles).toEqual([{ run: 1, nodeId: 1 }]);
    expect(processor.container.state.checks).toEqual({
      0: "partial",
      1: "excluded",
      2: "excluded",
      3: null,
    });
    expect(processor.container.state.status).toMatchObject({ totals: { items: 1, bytes: 10 } });
  });

  it("syncs with progress, then forgets the diff and keeps how it ended", async () => {
    const { processor, repository, syncs, activity } = await started();
    await built(processor, repository);

    const syncing = processor.sync();
    // The check comes first
    await settled();
    expect(activity.profileId).toBe(PROFILE);
    expect(processor.container.state.status).toMatchObject({ type: "syncing", run: 1 });
    const progress = { itemsDone: 1, itemsTotal: 3, bytesDone: 10, bytesTotal: 30 };
    syncs.progress(progress);
    expect(processor.container.state.status).toMatchObject({ progress });
    const report: SyncReport = { done: 3, failures: [], cancelled: false };
    syncs.finish(report);
    await syncing;

    expect(syncs.runs).toEqual([1]);
    expect(activity.profileId).toBeNull();
    expect(processor.container.state).toMatchObject({
      status: { type: "idle" },
      lastSync: report,
      dialog: null,
    });
    expect(processor.treeView(1)).toEqual({ expanded: [], scrollTop: 0 });
  });

  it("shows the failures of a sync at once", async () => {
    const { processor, repository, syncs } = await started();
    await built(processor, repository);

    const syncing = processor.sync();
    // The check comes first
    await settled();
    const failures = [{ path: "a.txt", type: "changed" as const }];
    syncs.finish({ done: 2, failures, cancelled: false });
    await syncing;

    expect(processor.container.state.dialog).toEqual({ type: "failures", failures });
    processor.closeDialog();
    processor.showFailures();
    expect(processor.container.state.dialog).toEqual({ type: "failures", failures });
  });

  it("the folders changed since the diff: asks to show the differences again", async () => {
    const { processor, repository, syncs, activity, log } = await started();
    await built(processor, repository);

    const syncing = processor.sync();
    // The check comes first
    await settled();
    syncs.fail(new DiffFailure("diffOutdated"));
    await syncing;

    expect(processor.container.state).toMatchObject({
      status: { type: "idle" },
      dialog: { type: "outdated" },
    });
    expect(activity.profileId).toBeNull();
    expect(log.logged).toEqual([]);
  });

  it("a mass deletion is asked about before the sync starts, and synced once confirmed", async () => {
    const { processor, repository, syncs, activity, log } = await started();
    await built(processor, repository);
    const shown = processor.container.state.status;
    syncs.massDeletion = 40;

    const asking = processor.sync();
    expect(processor.container.state.checking).toBe(true);
    expect(processor.canSync()).toBe(false);
    await asking;

    expect(syncs.checked).toEqual([1]);
    expect(syncs.runs).toEqual([]);
    expect(activity.profileId).toBeNull();
    expect(processor.container.state).toMatchObject({
      status: shown,
      checking: false,
      dialog: { type: "massDeletion", count: 40, run: 1 },
    });
    expect(log.logged).toEqual([]);

    const confirmed = processor.confirmMassDeletion();
    expect(processor.container.state).toMatchObject({ status: { type: "syncing" }, dialog: null });
    syncs.finish({ done: 40, failures: [], cancelled: false });
    await confirmed;

    expect(syncs.runs).toEqual([1]);
    expect(syncs.confirmed).toEqual([true]);
    expect(processor.container.state.status).toEqual({ type: "idle" });
  });

  it("a mass deletion not confirmed leaves the shown diff as it is", async () => {
    const { processor, repository, syncs } = await started();
    await built(processor, repository);
    const shown = processor.container.state.status;
    syncs.massDeletion = 40;

    await processor.sync();
    await processor.cancelMassDeletion();

    expect(processor.container.state).toMatchObject({ status: shown, dialog: null });
    expect(repository.cancelled).toEqual([]);
    expect(syncs.runs).toEqual([]);
  });

  it("nothing to ask: the sync starts after the check, not confirmed", async () => {
    const { processor, repository, syncs } = await started();
    await built(processor, repository);

    const syncing = processor.sync();
    await settled();
    expect(processor.container.state.status).toMatchObject({ type: "syncing" });
    syncs.finish({ done: 3, failures: [], cancelled: false });
    await syncing;

    expect(syncs.checked).toEqual([1]);
    expect(syncs.confirmed).toEqual([false]);
  });

  it("the core refusing a mass deletion the check did not see: asked about as well", async () => {
    const { processor, repository, syncs } = await started();
    await built(processor, repository);
    const shown = processor.container.state.status;

    const syncing = processor.sync();
    await settled();
    syncs.fail(new DiffFailure("massDeletion", null, undefined, 40));
    await syncing;

    expect(processor.container.state).toMatchObject({
      status: shown,
      dialog: { type: "massDeletion", count: 40, run: 1 },
    });
  });

  it("a failed check is shown as a failed sync, nothing started", async () => {
    const { processor, repository, syncs } = await started();
    await built(processor, repository);
    syncs.massDeletion = new DiffFailure("diffStale");

    await processor.sync();

    expect(syncs.runs).toEqual([]);
    expect(processor.container.state).toMatchObject({
      status: { type: "failed", kind: "diffStale" },
      checking: false,
    });
  });

  it("with the differences off, a mass deletion is asked about after the scan", async () => {
    const { processor, repository, syncs } = await started();
    processor.setShowDiff(false);
    syncs.massDeletion = 40;

    const going = processor.syncDirectly();
    repository.finish();
    await going;

    expect(syncs.runs).toEqual([]);
    expect(processor.container.state).toMatchObject({
      status: { type: "idle" },
      dialog: { type: "massDeletion", count: 40, root: null, run: 1 },
    });
    await processor.cancelMassDeletion();
    expect(processor.container.state.dialog).toBeNull();
    expect(repository.cancelled).toEqual([PROFILE]);
  });

  it("does not sync nothing, and keeps the diff while it syncs", async () => {
    const repository = new FakeRepository();
    const { processor, syncs } = await started(repository);
    await built(processor, repository);
    repository.toggled = {
      nodes: [{ id: 0, check: "excluded", included: NONE }],
      totals: { items: 0, bytes: 0 },
    };
    await processor.toggle(0);

    expect(processor.canSync()).toBe(false);
    await processor.sync();
    expect(syncs.runs).toEqual([]);

    repository.toggled = {
      nodes: [{ id: 0, check: "included", included: counts(1) }],
      totals: TOTALS,
    };
    await processor.toggle(0);
    void processor.sync();
    // The check comes first
    await settled();
    await processor.reset();
    await processor.build();
    expect(processor.container.state.status).toMatchObject({ type: "syncing" });
    expect(repository.cancelled).toEqual([]);
  });

  it("with the differences off, scans and syncs at once, the tree not shown", async () => {
    const { processor, repository, syncs, activity } = await started();
    processor.setShowDiff(false);

    const going = processor.syncDirectly();
    expect(processor.container.state.status).toEqual({ type: "building", scanned: 0 });
    repository.finish();
    await settled();
    expect(processor.container.state.status).toMatchObject({
      type: "syncing",
      root: null,
      run: 1,
    });
    expect(activity.profileId).toBe(PROFILE);
    const report: SyncReport = { done: 3, failures: [], cancelled: false };
    syncs.finish(report);
    await going;

    expect(syncs.runs).toEqual([1]);
    expect(processor.container.state).toMatchObject({ status: { type: "idle" }, lastSync: report });
  });

  it("with the differences off and nothing differing, forgets the diff and syncs nothing", async () => {
    const { processor, repository, syncs } = await started();
    processor.setShowDiff(false);

    const going = processor.syncDirectly();
    repository.finish(node(0, ""), { items: 0, bytes: 0 });
    await going;

    expect(syncs.runs).toEqual([]);
    expect(repository.cancelled).toEqual([PROFILE]);
    expect(processor.container.state).toMatchObject({
      status: { type: "idle" },
      lastSync: { done: 0, failures: [], cancelled: false },
    });
  });

  it("a cancel of the scan before a direct sync syncs nothing", async () => {
    const { processor, repository, syncs } = await started();
    processor.setShowDiff(false);

    const going = processor.syncDirectly();
    await processor.reset();
    repository.finish();
    await going;

    expect(syncs.runs).toEqual([]);
    expect(processor.container.state.status).toEqual({ type: "idle" });
  });

  it("turning the differences off keeps the shown diff for the sync", async () => {
    const { processor, repository } = await started();
    await built(processor, repository);

    processor.setShowDiff(false);

    expect(processor.container.state).toMatchObject({
      showDiff: false,
      status: { type: "ready", run: 1 },
    });
    expect(processor.canSync()).toBe(true);
  });

  it("builds nothing until the card lets it", async () => {
    const repository = new FakeRepository();
    const builds: unknown[] = [];
    const build = repository.build;
    repository.build = (id, onProgress) => {
      builds.push(id);
      return build(id, onProgress);
    };
    const processor = new DiffProcessor(
      PROFILE,
      repository,
      new FakeSyncs(),
      new MemoryDiffViewStore(),
      new MemorySyncActivity(),
      new MemoryChanges(),
      new RecordingLog(),
    );
    processor.container.attach();
    await processor.load();

    // Not told yet: blocked
    await processor.build();
    processor.setShowDiff(false);
    await processor.syncDirectly();
    expect(builds).toEqual([]);
    expect(processor.container.state.status).toEqual({ type: "idle" });
  });

  it("an error in the card keeps the shown diff from a sync and a new build", async () => {
    const { processor, repository, syncs } = await started();
    await built(processor, repository);

    processor.setBlocked(true);
    expect(processor.canSync()).toBe(false);
    await processor.sync();
    await processor.build();
    expect(syncs.runs).toEqual([]);
    expect(processor.container.state.status).toMatchObject({ type: "ready", run: 1 });

    processor.setBlocked(false);
    expect(processor.canSync()).toBe(true);
  });

  it("a cancel of the sync goes to the core", async () => {
    const { processor, repository, syncs } = await started();
    await built(processor, repository);

    void processor.sync();
    // The check comes first
    await settled();
    await processor.cancelSync();

    expect(syncs.cancelled).toEqual([PROFILE]);
  });
  describe("adding a node to the filter", () => {
    /** The card: a changed filter forgets the diff. */
    function withCard(processor: DiffProcessor, filterChanges: MemoryChanges) {
      let told = 0;
      filterChanges.subscribe(() => {
        told += 1;
        void processor.reset();
      });
      return () => told;
    }

    it("tells the card, then scans anew after the card's reset has landed", async () => {
      const repository = new FakeRepository();
      const filterChanges = new MemoryChanges();
      const { processor } = await started(repository, undefined, undefined, filterChanges);
      await built(processor, repository);
      const told = withCard(processor, filterChanges);
      const events: string[] = [];
      const { build, cancel } = repository;
      repository.build = (id, onProgress) => {
        events.push("build");
        return build(id, onProgress);
      };
      repository.cancel = async (id) => {
        events.push("cancel");
        await cancel(id);
      };

      const adding = processor.addToFilter(5);
      expect(processor.container.state.addingToFilter).toBe(5);
      await settled();

      expect(repository.added).toEqual([{ run: 1, nodeId: 5 }]);
      expect(told()).toBe(1);
      expect(events).toEqual(["cancel", "build"]);
      expect(processor.container.state.status).toEqual({ type: "building", scanned: 0 });
      expect(processor.container.state.addingToFilter).toBeNull();
      repository.finish();
      await adding;
      expect(processor.container.state.status).toMatchObject({ type: "ready", run: 2 });
    });

    it("ignores an add unless the diff is shown and nothing is on its way", async () => {
      const { processor, repository } = await started();
      await processor.addToFilter(5);
      await built(processor, repository);

      void processor.addToFilter(5);
      void processor.addToFilter(6);
      await settled();

      expect(repository.added).toEqual([{ run: 1, nodeId: 5 }]);
    });

    it("shows a failed add as a failure of the diff; logs only the unexpected", async () => {
      const { processor, repository, log } = await started();
      await built(processor, repository);
      repository.addFailure = new DiffFailure("syncBusy");

      await processor.addToFilter(5);
      expect(processor.container.state.status).toEqual({
        type: "failed",
        kind: "syncBusy",
        path: null,
      });
      expect(log.logged).toEqual([]);

      await built(processor, repository);
      repository.addFailure = new Error("bridge");
      await processor.addToFilter(5);
      expect(processor.container.state.status).toMatchObject({
        type: "failed",
        kind: "unexpected",
      });
      expect(log.logged).toEqual(["diff.addToFilter"]);
      expect(processor.container.state.addingToFilter).toBeNull();
    });

    it("shows the core's diff again when the shown one is another build", async () => {
      const { processor, repository } = await started();
      await built(processor, repository);
      repository.addFailure = new DiffFailure("diffStale");

      await processor.addToFilter(5);

      expect(processor.container.state.status).toMatchObject({ type: "ready", run: 1 });
    });
  });

  describe("the version of a conflict", () => {
    /** A two-way diff with `docs` (1) and in it `both.txt` (2) loaded. */
    async function twoWay() {
      const setup = await started();
      const { processor, repository } = setup;
      await built(processor, repository, "twoWay");
      repository.tree.set(0, [node(1, "docs")]);
      repository.tree.set(1, [node(2, "both.txt")]);
      await processor.children(0);
      await processor.children(1);
      return setup;
    }

    it("shows the way the diff goes", async () => {
      const { processor } = await twoWay();
      expect(processor.container.state.direction).toBe("twoWay");
    });

    it("is chosen by the core, the folder of the node and the node load anew", async () => {
      const { processor, repository } = await twoWay();
      repository.resolved = {
        node: node(2, "both.txt"),
        nodes: [
          { id: 2, check: "included", included: NONE },
          { id: 1, check: "included", included: counts(1) },
          { id: 0, check: "included", included: counts(2) },
        ],
        totals: { items: 5, bytes: 50 },
      };

      await processor.resolve(2, "source");

      expect(repository.resolves).toEqual([{ run: 1, nodeId: 2, winner: "source" }]);
      const state = processor.container.state;
      expect(state.reload).toEqual({ seq: 1, folders: [1, 2] });
      expect(state.status).toMatchObject({ type: "ready", totals: { items: 5, bytes: 50 } });
      expect(state.included).toMatchObject({ 0: counts(2), 1: counts(1) });
      expect(state.resolving).toBeNull();

      await processor.resolve(2, null);
      expect(repository.resolves[1]).toEqual({ run: 1, nodeId: 2, winner: null });
      expect(processor.container.state.reload?.seq).toBe(2);
    });

    it("waits: no sync, toggle, filter or other choice meanwhile", async () => {
      const { processor, repository } = await twoWay();
      let open = () => {};
      repository.resolveGate = new Promise((resolve) => {
        open = resolve;
      });

      const resolving = processor.resolve(2, "destination");
      expect(processor.container.state.resolving).toBe(2);
      expect(processor.canSync()).toBe(false);
      expect(processor.isFree()).toBe(false);
      await processor.toggle(1);
      await processor.resolve(2, "source");
      await processor.addToFilter(1);
      expect(repository.toggles).toEqual([]);
      expect(repository.resolves).toHaveLength(1);
      expect(repository.added).toEqual([]);

      open();
      await resolving;
      expect(processor.container.state.resolving).toBeNull();
      expect(processor.canSync()).toBe(true);
    });

    it("shows the core's diff again when the shown one is another build", async () => {
      const { processor, repository, log } = await twoWay();
      repository.resolveFailure = new DiffFailure("diffStale");

      await processor.resolve(2, "source");

      expect(processor.container.state.status).toMatchObject({ type: "ready", run: 1 });
      expect(processor.container.state.resolving).toBeNull();
      expect(log.logged).toEqual([]);
    });

    it("logs any other failure, the tree stays", async () => {
      const { processor, repository, log } = await twoWay();
      repository.resolveFailure = new Error("bridge");

      await processor.resolve(2, "source");

      expect(log.logged).toEqual(["diff.resolve"]);
      expect(processor.container.state.status).toMatchObject({ type: "ready" });
      expect(processor.container.state.reload).toBeNull();
    });
  });

  describe("update the differences", () => {
    it("is only two ways: the core forgets the last sync, then the differences are built", async () => {
      const { processor, repository } = await started();
      await processor.refresh();
      expect(repository.forgotten).toEqual([]);

      processor.setTwoWay(true);
      await built(processor, repository, "twoWay");
      const refreshing = processor.refresh();
      expect(processor.container.state.refreshing).toBe(true);
      await settled();
      expect(repository.forgotten).toEqual([PROFILE]);
      expect(processor.container.state.status).toEqual({ type: "building", scanned: 0 });
      expect(processor.container.state.refreshing).toBe(false);

      repository.finish(node(0, ""), TOTALS, "twoWay");
      await refreshing;
      expect(processor.container.state.status).toMatchObject({ type: "ready", run: 2 });
    });

    it("waits for a build, a choice of a conflict, the card", async () => {
      const { processor, repository } = await started();
      processor.setTwoWay(true);
      void processor.build();
      await processor.refresh();
      expect(repository.forgotten).toEqual([]);
      repository.finish(node(0, ""), TOTALS, "twoWay");
      await settled();

      repository.resolveGate = new Promise(() => {});
      void processor.resolve(0, "source");
      await processor.refresh();
      expect(repository.forgotten).toEqual([]);
    });

    it("shows a failure, the diff goes", async () => {
      const { processor, repository, log } = await started();
      processor.setTwoWay(true);
      await built(processor, repository, "twoWay");
      repository.forgetFailure = new DiffFailure("syncBusy");

      await processor.refresh();

      expect(processor.container.state.status).toEqual({
        type: "failed",
        kind: "syncBusy",
        path: null,
      });
      expect(processor.container.state.refreshing).toBe(false);
      expect(log.logged).toEqual([]);
    });
  });
});

import type { SyncActivity } from "@/core/activity/SyncActivity";
import type { Changes } from "@/core/changes/Changes";
import type { ErrorLog } from "@/core/log/ErrorLog";
import {
  ScreenContainer,
  type LaunchScope,
  type NoEffect,
  type Processor,
} from "@/core/mvi/ScreenContainer";

import { diffFailureOf } from "../../domain/DiffFailure";
import {
  NO_CHANGES,
  type ChangeCounts,
  type DiffNode,
  type DiffReady,
  type Side,
  type Toggled,
} from "../../domain/DiffNode";
import type { DiffRepository } from "../../domain/DiffRepository";
import type { DiffView, DiffViewStore } from "../../domain/DiffViewStore";
import { NO_SYNC_PROGRESS } from "../../domain/SyncReport";
import type { SyncRepository } from "../../domain/SyncRepository";
import { initialDiffState, type DiffState, type DiffStatus } from "./DiffState";

/** Where the tree of a build was left: its open folders and its scroll. */
export interface TreeView {
  expanded: string[];
  scrollTop: number;
}

/**
 * The diff of one profile: the button of the card builds, syncs and cancels, the tree panel shows it and
 * its checkboxes. One for both, made anew each time the profile's tab is shown: the diff is the core's,
 * kept between the visits, and so is how it was left (`DiffViewStore`). A build does not outlive the tab -
 * leaving it cancels; a sync keeps the tabs where they are (`SyncActivity`). A node added to the filter
 * from the tree tells the card (`filterChanges`) and scans anew.
 */
export class DiffProcessor implements Processor<DiffState, NoEffect> {
  readonly container: ScreenContainer<DiffState, NoEffect>;

  // Only the latest request may change the status: an older one ends after it was cancelled or replaced
  private request = 0;
  private pendingToggles = 0;
  /** The cancel of the last reset on its way: a new build waits for it - it would be cancelled too. */
  private cancelling: Promise<void> | null = null;
  /** The folder of each loaded node: a toggle changes what is inside it too. */
  private readonly parents = new Map<number, number>();
  /** The counts of each loaded node, all of them: what it syncs once included again. */
  private readonly changes = new Map<number, ChangeCounts>();

  constructor(
    private readonly profileId: string,
    private readonly repository: DiffRepository,
    private readonly syncs: SyncRepository,
    private readonly views: DiffViewStore,
    private readonly activity: SyncActivity,
    private readonly filterChanges: Changes,
    private readonly errorLog: ErrorLog,
  ) {
    this.container = new ScreenContainer<DiffState, NoEffect>({
      ...initialDiffState,
      showAll: views.get(profileId).showAll,
    });
  }

  start(): void {
    void this.load();
  }

  stop(): void {
    if (this.container.state.status.type === "building") void this.reset();
  }

  /** Shows the diff the core kept for the profile, if any. */
  load(): Promise<void> {
    const request = ++this.request;
    this.container.reduce((s) => ({ ...s, status: { type: "loading" } }));
    return this.container.launch(async (scope) => {
      let ready = null;
      try {
        ready = await this.repository.current(this.profileId);
      } catch (error) {
        this.errorLog.unexpected("diff.load", error);
      }
      if (request !== this.request) return;
      this.parents.clear();
      this.changes.clear();
      scope.reduce((s) => ({
        ...s,
        status: ready
          ? { type: "ready", root: ready.root, run: ready.run, totals: ready.totals }
          : { type: "idle" },
        ...(ready ? { direction: ready.direction } : {}),
        ...(ready ? rootMarks(ready.root) : { checks: {}, included: {} }),
      }));
    });
  }

  /** Whether the differences are shown before the sync - as the card of the profile has it. */
  setShowDiff(showDiff: boolean): void {
    if (this.container.state.showDiff === showDiff) return;
    this.container.reduce((s) => ({ ...s, showDiff }));
  }

  /** Whether the profile syncs both ways - as the card of the profile has it. */
  setTwoWay(twoWay: boolean): void {
    if (this.container.state.twoWay === twoWay) return;
    this.container.reduce((s) => ({ ...s, twoWay }));
  }

  /** Whether the card lets the profile be scanned and synced now; a build or a sync on goes on. */
  setBlocked(blocked: boolean): void {
    if (this.container.state.blocked === blocked) return;
    this.container.reduce((s) => ({ ...s, blocked }));
  }

  /**
   * Scans the folders anew; ignored while the kept diff is asked for, a build or a sync is on, or the card
   * blocks it.
   */
  build(): Promise<void> {
    return this.scan(async (scope, { root, run, totals, direction }) => {
      this.updateView({ run, expanded: [], scrollTop: 0 });
      this.parents.clear();
      this.changes.clear();
      scope.reduce((s) => ({
        ...s,
        status: { type: "ready", root, run, totals },
        direction,
        ...rootMarks(root),
      }));
    });
  }

  /**
   * Scans the folders and syncs all that differs at once, the tree not shown; the cancel works on both.
   * Nothing differs - the diff is forgotten, nothing is synced.
   */
  syncDirectly(): Promise<void> {
    return this.scan(async (scope, { run, totals }) => {
      if (totals.items > 0) {
        await this.checkThenSync(scope, null, run);
        return;
      }
      await this.reset();
      scope.reduce((s) => ({ ...s, lastSync: { done: 0, failures: [], cancelled: false } }));
    });
  }

  /**
   * «Compare anew» - two ways only: the core forgets what the last sync left - the folders were
   * replaced or restored - and the differences are shown anew as at the first sync: nothing is deleted,
   * what differs is a conflict. Ignored as `build`, and while a node of the shown diff changes.
   */
  refresh(): Promise<void> {
    const { status, blocked, twoWay, refreshing } = this.container.state;
    const { type } = status;
    const busy = type === "loading" || type === "building" || type === "syncing";
    if (!twoWay || refreshing || blocked || busy || (type === "ready" && !this.isFree())) {
      return Promise.resolve();
    }
    this.request += 1;
    this.container.reduce((s) => ({ ...s, refreshing: true }));
    return this.container.launch(async (scope) => {
      try {
        await this.repository.forgetLastSync(this.profileId);
      } catch (error) {
        const { kind, path } = diffFailureOf(error);
        if (kind === "unexpected") this.errorLog.unexpected("diff.refresh", error);
        this.forgetTree();
        scope.reduce((s) => ({
          ...s,
          refreshing: false,
          status: { type: "failed", kind, path },
          checks: {},
          included: {},
        }));
        return;
      }
      // The core's diff is gone with it
      this.forgetTree();
      scope.reduce((s) => ({
        ...s,
        refreshing: false,
        status: { type: "idle" },
        checks: {},
        included: {},
      }));
      if (scope.isActive()) await this.build();
    });
  }

  /** The scan of `build` and `syncDirectly`; `then` - what is done with the diff while still current. */
  private scan(
    then: (scope: LaunchScope<DiffState, NoEffect>, ready: DiffReady) => Promise<void>,
  ): Promise<void> {
    const { status, blocked } = this.container.state;
    const { type } = status;
    if (blocked || type === "loading" || type === "building" || type === "syncing") {
      return Promise.resolve();
    }
    const request = ++this.request;
    const isCurrent = () => request === this.request;

    this.container.reduce((s) => ({
      ...s,
      status: { type: "building", scanned: 0 },
      lastSync: null,
      dialog: null,
    }));
    return this.container.launch(async (scope) => {
      if (this.cancelling) {
        await this.cancelling;
        if (!isCurrent()) return;
      }
      let ready: DiffReady;
      try {
        ready = await this.repository.build(this.profileId, (scanned) => {
          if (isCurrent()) scope.reduce((s) => ({ ...s, status: { type: "building", scanned } }));
        });
      } catch (error) {
        if (!isCurrent()) return;
        const { kind, path } = diffFailureOf(error);
        if (kind === "unexpected") this.errorLog.unexpected("diff.build", error);
        scope.reduce((s) => ({
          ...s,
          status: kind === "cancelled" ? { type: "idle" } : { type: "failed", kind, path },
        }));
        return;
      }
      if (isCurrent()) await then(scope, ready);
    });
  }

  /**
   * Stops the build, or forgets the shown diff - also when the folders of the card change. Not during a
   * sync: the card waits for it.
   */
  reset(): Promise<void> {
    if (this.container.state.status.type === "syncing") return Promise.resolve();
    this.request += 1;
    this.forgetTree();
    this.container.reduce((s) => ({
      ...s,
      status: { type: "idle" },
      checks: {},
      included: {},
      lastSync: null,
    }));
    const cancelling = this.repository
      .cancel(this.profileId)
      .catch((error: unknown) => {
        this.errorLog.unexpected("diff.reset", error);
      })
      .finally(() => {
        if (this.cancelling === cancelling) this.cancelling = null;
      });
    this.cancelling = cancelling;
    return cancelling;
  }

  /**
   * Adds a node of the shown diff to the profile's filter - «leave it out from now on» - and scans anew: the
   * card reads its filter again first (its reset of the diff comes before the new build). Ignored unless the
   * diff is shown and nothing is on its way; a failure is shown as of the diff, the tree goes.
   */
  addToFilter(nodeId: number): Promise<void> {
    if (!this.isFree()) return Promise.resolve();
    const { status } = this.container.state;
    if (status.type !== "ready") return Promise.resolve();
    const { run } = status;

    this.container.reduce((s) => ({ ...s, addingToFilter: nodeId }));
    return this.container.launch(async (scope) => {
      try {
        await this.repository.addToFilter(this.profileId, run, nodeId);
      } catch (error) {
        scope.reduce((s) => ({ ...s, addingToFilter: null }));
        const { kind, path } = diffFailureOf(error);
        // Another build or none: the core's diff is shown again
        if (kind === "diffStale" || kind === "diffNotReady") {
          await this.load();
          return;
        }
        if (kind === "unexpected") this.errorLog.unexpected("diff.addToFilter", error);
        this.forgetTree();
        scope.reduce((s) => ({
          ...s,
          status: { type: "failed", kind, path },
          checks: {},
          included: {},
        }));
        return;
      }
      scope.reduce((s) => ({ ...s, addingToFilter: null }));
      if (!scope.isActive()) return;
      this.filterChanges.notify();
      await this.build();
    });
  }

  /** Checks or unchecks a node of the shown diff, with all it holds; the core says what changed. */
  toggle(nodeId: number): Promise<void> {
    const { status, resolving } = this.container.state;
    if (status.type !== "ready" || resolving !== null) return Promise.resolve();
    const { run } = status;

    this.pendingToggles += 1;
    this.container.reduce((s) => ({ ...s, toggling: true }));
    return this.container.launch(async (scope) => {
      try {
        const toggled = await this.repository.toggle(this.profileId, run, nodeId);
        scope.reduce((s) =>
          s.status.type === "ready" && s.status.run === run
            ? {
                ...s,
                status: { ...s.status, totals: toggled.totals },
                ...this.applied(s, nodeId, toggled),
              }
            : s,
        );
      } catch (error) {
        const { kind } = diffFailureOf(error);
        // Another build or none: the core's diff is shown again
        if (kind === "diffStale" || kind === "diffNotReady") void this.load();
        else this.errorLog.unexpected("diff.toggle", error);
      } finally {
        this.pendingToggles -= 1;
        const toggling = this.pendingToggles > 0;
        scope.reduce((s) => ({ ...s, toggling }));
      }
    });
  }

  /**
   * Chooses the version of a conflict of the shown diff - `winner` the side kept, `null` back to the
   * conflict; the tree loads the node and its folder anew. Ignored unless the diff is shown and nothing is
   * on its way.
   */
  resolve(nodeId: number, winner: Side | null): Promise<void> {
    if (!this.isFree()) return Promise.resolve();
    const { status } = this.container.state;
    if (status.type !== "ready") return Promise.resolve();
    const { run } = status;

    this.container.reduce((s) => ({ ...s, resolving: nodeId }));
    return this.container.launch(async (scope) => {
      try {
        const resolved = await this.repository.resolve(this.profileId, run, nodeId, winner);
        this.changes.set(nodeId, resolved.node.changes);
        const parent = this.parents.get(nodeId);
        const folders = parent === undefined ? [nodeId] : [parent, nodeId];
        scope.reduce((s) =>
          s.status.type === "ready" && s.status.run === run
            ? {
                ...s,
                status: { ...s.status, totals: resolved.totals },
                ...this.applied(s, nodeId, resolved),
                reload: { seq: (s.reload?.seq ?? 0) + 1, folders },
              }
            : s,
        );
      } catch (error) {
        const { kind } = diffFailureOf(error);
        // Another build or none: the core's diff is shown again
        if (kind === "diffStale" || kind === "diffNotReady") void this.load();
        else this.errorLog.unexpected("diff.resolve", error);
      } finally {
        scope.reduce((s) => ({ ...s, resolving: null }));
      }
    });
  }

  /** Whether a node of the shown diff can be changed now: a menu of it chosen - nothing else on its way. */
  isFree(): boolean {
    const { status, toggling, resolving, addingToFilter, checking } = this.container.state;
    return (
      status.type === "ready" &&
      !toggling &&
      resolving === null &&
      addingToFilter === null &&
      !checking
    );
  }

  /**
   * Whether the shown diff can be synced now: something is included, no toggle or choice is on its way,
   * the card does not block it.
   */
  canSync(): boolean {
    const { status, toggling, resolving, blocked, checking } = this.container.state;
    return (
      status.type === "ready" &&
      status.totals.items > 0 &&
      !toggling &&
      resolving === null &&
      !checking &&
      !blocked
    );
  }

  /**
   * Syncs the included part of the shown diff. The tabs wait meanwhile; after it the diff is forgotten -
   * the folders are another now - and the failures, if any, are shown at once.
   */
  sync(): Promise<void> {
    const { status } = this.container.state;
    if (status.type !== "ready" || !this.canSync()) return Promise.resolve();
    const { root, run } = status;
    return this.container.launch((scope) => this.checkThenSync(scope, root, run));
  }

  /**
   * The mass deletion asked about is confirmed: the diff is synced. Ignored unless the question is open.
   */
  confirmMassDeletion(): Promise<void> {
    const { dialog } = this.container.state;
    if (dialog?.type !== "massDeletion") return Promise.resolve();
    const { root, run } = dialog;
    this.container.reduce((s) => ({ ...s, dialog: null }));
    return this.container.launch((scope) => this.runSync(scope, root, run, true));
  }

  /**
   * The mass deletion asked about is not done: the shown diff stays; synced without showing it - the
   * diff is forgotten.
   */
  cancelMassDeletion(): Promise<void> {
    const { dialog } = this.container.state;
    if (dialog?.type !== "massDeletion") return Promise.resolve();
    this.closeDialog();
    return dialog.root === null ? this.reset() : Promise.resolve();
  }

  /**
   * Asks the core first whether the sync of the diff `run` deletes or replaces much of a side: then the
   * question - nothing is started; else the sync. `root` - the tree shown, `null` - none.
   */
  private async checkThenSync(
    scope: LaunchScope<DiffState, NoEffect>,
    root: DiffNode | null,
    run: number,
  ): Promise<void> {
    const request = this.request;
    scope.reduce((s) => ({ ...s, checking: true }));
    let count: number | null;
    try {
      count = await this.syncs.check(this.profileId, run);
    } catch (error) {
      scope.reduce((s) => ({ ...s, checking: false }));
      if (request === this.request) this.syncFailed(scope, error);
      return;
    }
    scope.reduce((s) => ({ ...s, checking: false }));
    // Reset or built anew meanwhile
    if (request !== this.request) return;
    if (count === null) {
      await this.runSync(scope, root, run);
      return;
    }
    this.askMassDeletion(scope, count, root, run, this.container.state.status);
  }

  /** The question of a mass deletion; `status` - the shown one, or none when synced without showing. */
  private askMassDeletion(
    scope: LaunchScope<DiffState, NoEffect>,
    count: number,
    root: DiffNode | null,
    run: number,
    status: DiffStatus,
  ): void {
    scope.reduce((s) => ({
      ...s,
      status: status.type === "ready" ? status : { type: "idle" },
      dialog: { type: "massDeletion", count, root, run },
    }));
  }

  /**
   * Syncs the diff `run`; `root` - the tree shown meanwhile, `null` - none. The core refuses a mass
   * deletion not confirmed - asked about then, as by `checkThenSync`.
   */
  private async runSync(
    scope: LaunchScope<DiffState, NoEffect>,
    root: DiffNode | null,
    run: number,
    massDeletionConfirmed = false,
  ): Promise<void> {
    const request = ++this.request;
    const before = this.container.state.status;

    this.activity.begin(this.profileId);
    scope.reduce((s) => ({
      ...s,
      status: { type: "syncing", root, run, progress: NO_SYNC_PROGRESS },
    }));
    try {
      const report = await this.syncs.run(
        this.profileId,
        run,
        massDeletionConfirmed,
        (progress) => {
          if (request !== this.request) return;
          scope.reduce((s) =>
            s.status.type === "syncing" ? { ...s, status: { ...s.status, progress } } : s,
          );
        },
      );
      this.forgetTree();
      scope.reduce((s) => ({
        ...s,
        status: { type: "idle" },
        checks: {},
        included: {},
        lastSync: report,
        dialog: report.failures.length > 0 ? { type: "failures", failures: report.failures } : null,
      }));
    } catch (error) {
      const { kind, count } = diffFailureOf(error);
      // Nothing done, the diff is ready still: shown again as it was
      if (kind === "massDeletion") {
        this.askMassDeletion(scope, count ?? 0, root, run, before);
        return;
      }
      this.syncFailed(scope, error);
    } finally {
      this.activity.end(this.profileId);
    }
  }

  /** A check or a sync failed: the diff is forgotten - the folders changed, or it is not the core's. */
  private syncFailed(scope: LaunchScope<DiffState, NoEffect>, error: unknown): void {
    this.forgetTree();
    const { kind, path } = diffFailureOf(error);
    if (kind === "unexpected") this.errorLog.unexpected("diff.sync", error);
    scope.reduce((s) => ({
      ...s,
      checks: {},
      included: {},
      ...(kind === "diffOutdated"
        ? { status: { type: "idle" }, dialog: { type: "outdated" } }
        : { status: { type: "failed", kind, path } }),
    }));
  }

  /** Stops the sync before its next step; what was done stays done. */
  cancelSync(): Promise<void> {
    if (this.container.state.status.type !== "syncing") return Promise.resolve();
    return this.syncs.cancel(this.profileId).catch((error: unknown) => {
      this.errorLog.unexpected("diff.cancelSync", error);
    });
  }

  /** The failures of the last sync, again. */
  showFailures(): void {
    const failures = this.container.state.lastSync?.failures ?? [];
    if (failures.length === 0) return;
    this.container.reduce((s) => ({ ...s, dialog: { type: "failures", failures } }));
  }

  closeDialog(): void {
    this.container.reduce((s) => ({ ...s, dialog: null }));
  }

  toggleShowAll(): void {
    const showAll = !this.container.state.showAll;
    this.updateView({ showAll });
    this.container.reduce((s) => ({ ...s, showAll }));
  }

  /** How the tree of the build `run` was left; a tree of another build starts closed, at the top. */
  treeView(run: number): TreeView {
    const view = this.views.get(this.profileId);
    return view.run === run
      ? { expanded: view.expanded, scrollTop: view.scrollTop }
      : { expanded: [], scrollTop: 0 };
  }

  rememberExpanded(run: number, expanded: string[]): void {
    if (this.views.get(this.profileId).run === run) this.updateView({ expanded });
  }

  rememberScroll(run: number, scrollTop: number): void {
    if (this.views.get(this.profileId).run === run) this.updateView({ scrollTop });
  }

  /**
   * The children of a folder for the tree, their checkboxes kept. A diff forgotten meanwhile has none; any
   * other failure is logged and shows the folder empty.
   */
  async children(nodeId: number): Promise<DiffNode[]> {
    try {
      const children = await this.repository.children(
        this.profileId,
        nodeId,
        this.container.state.showAll,
      );
      for (const child of children) {
        this.parents.set(child.id, nodeId);
        this.changes.set(child.id, child.changes);
      }
      this.container.reduce((s) => ({
        ...s,
        checks: { ...s.checks, ...Object.fromEntries(children.map((c) => [c.id, c.check])) },
        included: {
          ...s.included,
          ...Object.fromEntries(children.map((c) => [c.id, c.included])),
        },
      }));
      return children;
    } catch (error) {
      if (diffFailureOf(error).kind !== "diffNotReady") {
        this.errorLog.unexpected("diff.children", error);
      }
      return [];
    }
  }

  /**
   * The checkboxes and the counts after a toggle: what is inside the node takes its state - all its counts
   * when included, none when excluded; the node and the folders above it - the core's.
   */
  private applied(
    s: DiffState,
    nodeId: number,
    toggled: Toggled,
  ): Pick<DiffState, "checks" | "included"> {
    const own = toggled.nodes[0]?.check ?? null;
    const checks = { ...s.checks };
    const included = { ...s.included };
    for (const key of Object.keys(checks)) {
      const id = Number(key);
      if (!this.isInside(id, nodeId)) continue;
      if (checks[id] !== null) checks[id] = own;
      included[id] = own === "excluded" ? NO_CHANGES : (this.changes.get(id) ?? NO_CHANGES);
    }
    for (const node of toggled.nodes) {
      checks[node.id] = node.check;
      included[node.id] = node.included;
    }
    return { checks, included };
  }

  private isInside(id: number, folder: number): boolean {
    for (
      let parent = this.parents.get(id);
      parent !== undefined;
      parent = this.parents.get(parent)
    ) {
      if (parent === folder) return true;
    }
    return false;
  }

  private forgetTree(): void {
    this.parents.clear();
    this.changes.clear();
    this.updateView({ run: null, expanded: [], scrollTop: 0 });
  }

  private updateView(patch: Partial<DiffView>): void {
    this.views.set(this.profileId, { ...this.views.get(this.profileId), ...patch });
  }
}

/** The checkbox and the counts of a new tree: of its root only. */
function rootMarks(root: DiffNode): Pick<DiffState, "checks" | "included"> {
  return { checks: { [root.id]: root.check }, included: { [root.id]: root.included } };
}

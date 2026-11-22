import type { ErrorLog } from "@/core/log/ErrorLog";
import { ScreenContainer, type NoEffect, type Processor } from "@/core/mvi/ScreenContainer";

import { diffFailureOf } from "../../domain/DiffFailure";
import type { DiffNode } from "../../domain/DiffNode";
import type { DiffRepository } from "../../domain/DiffRepository";
import type { DiffView, DiffViewStore } from "../../domain/DiffViewStore";
import { initialDiffState, type DiffState } from "./DiffState";

/** Where the tree of a build was left: its open folders and its scroll. */
export interface TreeView {
  expanded: string[];
  scrollTop: number;
}

/**
 * The diff of one profile: the button of the card starts and cancels it, the tree panel shows it. One for
 * both, made anew each time the profile's tab is shown: the diff is the core's, kept between the visits,
 * and so is how it was left (`DiffViewStore`). A build does not outlive the tab - leaving it cancels.
 */
export class DiffProcessor implements Processor<DiffState, NoEffect> {
  readonly container: ScreenContainer<DiffState, NoEffect>;

  // Only the latest request may change the status: an older one ends after it was cancelled or replaced
  private request = 0;

  constructor(
    private readonly profileId: string,
    private readonly repository: DiffRepository,
    private readonly views: DiffViewStore,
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
      scope.reduce((s) => ({
        ...s,
        status: ready ? { type: "ready", root: ready.root, run: ready.run } : { type: "idle" },
      }));
    });
  }

  /** Scans the folders anew; ignored while the kept diff is asked for or a build is on. */
  build(): Promise<void> {
    const { type } = this.container.state.status;
    if (type === "loading" || type === "building") return Promise.resolve();
    const request = ++this.request;
    const isCurrent = () => request === this.request;

    this.container.reduce((s) => ({ ...s, status: { type: "building", scanned: 0 } }));
    return this.container.launch(async (scope) => {
      try {
        const { root, run } = await this.repository.build(this.profileId, (scanned) => {
          if (isCurrent()) scope.reduce((s) => ({ ...s, status: { type: "building", scanned } }));
        });
        if (!isCurrent()) return;
        this.updateView({ run, expanded: [], scrollTop: 0 });
        scope.reduce((s) => ({ ...s, status: { type: "ready", root, run } }));
      } catch (error) {
        if (!isCurrent()) return;
        const { kind, path } = diffFailureOf(error);
        if (kind === "unexpected") this.errorLog.unexpected("diff.build", error);
        scope.reduce((s) => ({
          ...s,
          status: kind === "cancelled" ? { type: "idle" } : { type: "failed", kind, path },
        }));
      }
    });
  }

  /** Stops the build, or forgets the shown diff - also when the folders of the card change. */
  reset(): Promise<void> {
    this.request += 1;
    this.updateView({ run: null, expanded: [], scrollTop: 0 });
    this.container.reduce((s) => ({ ...s, status: { type: "idle" } }));
    return this.repository.cancel(this.profileId).catch((error: unknown) => {
      this.errorLog.unexpected("diff.reset", error);
    });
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
   * The children of a folder for the tree. A diff forgotten meanwhile has none; any other failure is
   * logged and shows the folder empty.
   */
  async children(nodeId: number): Promise<DiffNode[]> {
    try {
      return await this.repository.children(this.profileId, nodeId, this.container.state.showAll);
    } catch (error) {
      if (diffFailureOf(error).kind !== "diffNotReady") {
        this.errorLog.unexpected("diff.children", error);
      }
      return [];
    }
  }

  private updateView(patch: Partial<DiffView>): void {
    this.views.set(this.profileId, { ...this.views.get(this.profileId), ...patch });
  }
}

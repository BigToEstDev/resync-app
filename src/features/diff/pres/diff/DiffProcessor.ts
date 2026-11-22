import type { ErrorLog } from "@/core/log/ErrorLog";
import { ScreenContainer, type NoEffect, type Processor } from "@/core/mvi/ScreenContainer";

import { diffFailureOf } from "../../domain/DiffFailure";
import type { DiffNode } from "../../domain/DiffNode";
import type { DiffRepository } from "../../domain/DiffRepository";
import { initialDiffState, type DiffState } from "./DiffState";

/**
 * The diff of one profile: the button of the card starts and cancels it, the tree panel shows it. One for
 * both, made anew for every profile.
 */
export class DiffProcessor implements Processor<DiffState, NoEffect> {
  readonly container = new ScreenContainer<DiffState, NoEffect>(initialDiffState);

  // Only the latest build may change the state: an older one ends after it was cancelled or replaced
  private run = 0;

  constructor(
    private readonly profileId: string,
    private readonly repository: DiffRepository,
    private readonly errorLog: ErrorLog,
  ) {}

  /** Scans the folders anew; ignored while a build is on. */
  build(): Promise<void> {
    if (this.container.state.status.type === "building") return Promise.resolve();
    const run = ++this.run;
    const isCurrent = () => run === this.run;

    this.container.reduce((s) => ({ ...s, status: { type: "building", scanned: 0 } }));
    return this.container.launch(async (scope) => {
      try {
        const root = await this.repository.build(this.profileId, (scanned) => {
          if (isCurrent()) scope.reduce((s) => ({ ...s, status: { type: "building", scanned } }));
        });
        if (isCurrent()) scope.reduce((s) => ({ ...s, status: { type: "ready", root, run } }));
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
    this.run += 1;
    this.container.reduce((s) => ({ ...s, status: { type: "idle" } }));
    return this.repository.cancel(this.profileId).catch((error: unknown) => {
      this.errorLog.unexpected("diff.reset", error);
    });
  }

  toggleShowAll(): void {
    this.container.reduce((s) => ({ ...s, showAll: !s.showAll }));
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
}

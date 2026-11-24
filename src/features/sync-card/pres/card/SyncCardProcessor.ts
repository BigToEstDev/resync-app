import type { Changes } from "@/core/changes/Changes";
import type { FolderPicker } from "@/core/dialog/FolderPicker";
import type { ErrorLog } from "@/core/log/ErrorLog";
import type { DeletionMode } from "@/core/sync/Deletion";
import { ScreenContainer, type Processor } from "@/core/mvi/ScreenContainer";

import { syncCardFailureKind } from "../../domain/SyncCardFailure";
import type { SyncCardRepository } from "../../domain/SyncCardRepository";
import {
  samePair,
  swapped,
  toggledDirection,
  withDeletion,
  withFolder,
  withShowDiff,
  type CardFolder,
  type SyncPair,
} from "../../domain/SyncPair";
import { initialSyncCardState, type SyncCardEffect, type SyncCardState } from "./SyncCardState";

/**
 * The card of one profile: its two folders, the way between them, whether the differences are shown
 * before the sync, where the deleted files go. Every change is saved at once and shown as the core saved
 * it; a refused one leaves the card as it was, with the reason. Changed elsewhere (`Changes`, the
 * settings) - read anew.
 */
export class SyncCardProcessor implements Processor<SyncCardState, SyncCardEffect> {
  readonly container = new ScreenContainer<SyncCardState, SyncCardEffect>(initialSyncCardState);
  private unsubscribe: (() => void) | null = null;

  constructor(
    private readonly profileId: string,
    private readonly repository: SyncCardRepository,
    private readonly folderPicker: FolderPicker,
    private readonly changes: Changes,
    private readonly errorLog: ErrorLog,
  ) {}

  start(): void {
    this.unsubscribe?.();
    this.unsubscribe = this.changes.subscribe(() => void this.load());
    void this.load();
  }

  stop(): void {
    this.unsubscribe?.();
    this.unsubscribe = null;
  }

  load(): Promise<void> {
    this.container.reduce((s) => ({ ...s, status: "loading", error: null }));
    return this.container.launch(async (scope) => {
      try {
        const pair = await this.repository.get(this.profileId);
        scope.reduce((s) => ({ ...s, status: "ready", pair }));
      } catch (error) {
        this.errorLog.unexpected("syncCard.load", error);
        scope.reduce((s) => ({ ...s, status: "failed" }));
      }
    });
  }

  /** A side of the pair or the versions folder; the dialog opens at the current one. */
  pickFolder(field: CardFolder): Promise<void> {
    if (!this.idle()) return Promise.resolve();
    const from = this.container.state.pair[field];

    this.container.reduce((s) => ({ ...s, picking: field }));
    return this.container.launch(async (scope) => {
      let chosen: string | null;
      try {
        chosen = await this.folderPicker.pick(from);
      } catch (error) {
        this.errorLog.unexpected("syncCard.pickFolder", error);
        scope.reduce((s) => ({ ...s, picking: null, error: { field, kind: "unexpected" } }));
        return;
      }
      scope.reduce((s) => ({ ...s, picking: null }));
      if (chosen === null || !scope.isActive()) return;
      await this.save(withFolder(this.container.state.pair, field, chosen), field);
    });
  }

  toggleDirection(): Promise<void> {
    if (!this.idle()) return Promise.resolve();
    return this.save(toggledDirection(this.container.state.pair), null);
  }

  swap(): Promise<void> {
    if (!this.idle()) return Promise.resolve();
    return this.save(swapped(this.container.state.pair), null);
  }

  /**
   * Shows the differences before the sync again, or asks first to stop showing them. The diff already
   * shown stays: the sync goes by it.
   */
  toggleShowDiff(): Promise<void> {
    if (!this.idle()) return Promise.resolve();
    const { pair } = this.container.state;
    if (pair.showDiff) {
      this.container.reduce((s) => ({ ...s, confirmingNoDiff: true }));
      return Promise.resolve();
    }
    return this.save(withShowDiff(pair, true), null);
  }

  confirmNoDiff(): Promise<void> {
    if (!this.container.state.confirmingNoDiff) return Promise.resolve();
    this.container.reduce((s) => ({ ...s, confirmingNoDiff: false }));
    if (!this.idle()) return Promise.resolve();
    return this.save(withShowDiff(this.container.state.pair, false), null);
  }

  cancelNoDiff(): void {
    this.container.reduce((s) => ({ ...s, confirmingNoDiff: false }));
  }

  /**
   * Where the deleted files of the profile go; «for good» - only once confirmed. The versions folder is
   * kept for when it is chosen again.
   */
  setDeletion(deletion: DeletionMode): Promise<void> {
    if (!this.idle() || this.container.state.pair.deletion === deletion) return Promise.resolve();
    if (deletion === "permanent") {
      this.container.reduce((s) => ({ ...s, confirmingPermanent: true }));
      return Promise.resolve();
    }
    return this.saveDeletion(deletion);
  }

  confirmPermanent(): Promise<void> {
    if (!this.container.state.confirmingPermanent) return Promise.resolve();
    this.container.reduce((s) => ({ ...s, confirmingPermanent: false }));
    if (!this.idle()) return Promise.resolve();
    return this.saveDeletion("permanent");
  }

  cancelPermanent(): void {
    this.container.reduce((s) => ({ ...s, confirmingPermanent: false }));
  }

  private saveDeletion(deletion: DeletionMode): Promise<void> {
    // A refusal is about the versions folder: the only mode that checks a folder
    return this.save(withDeletion(this.container.state.pair, deletion), "versions");
  }

  private idle(): boolean {
    const { status, picking, saving } = this.container.state;
    return status === "ready" && picking === null && !saving;
  }

  /** `field` - the field the change is about: a refusal is shown under it. */
  private save(next: SyncPair, field: CardFolder | null): Promise<void> {
    this.container.reduce((s) => ({ ...s, saving: true, error: null }));
    return this.container.launch(async (scope) => {
      try {
        const before = this.container.state.pair;
        const pair = await this.repository.update(this.profileId, next);
        scope.reduce((s) => ({ ...s, pair, saving: false }));
        if (!samePair(before, pair)) scope.post({ type: "pairChanged" });
      } catch (error) {
        const kind = syncCardFailureKind(error);
        if (kind === "unexpected") this.errorLog.unexpected("syncCard.save", error);
        scope.reduce((s) => ({ ...s, saving: false, error: { field, kind } }));
      }
    });
  }
}

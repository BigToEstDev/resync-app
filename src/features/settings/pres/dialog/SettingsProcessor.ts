import type { SyncActivity } from "@/core/activity/SyncActivity";
import type { Changes } from "@/core/changes/Changes";
import type { ErrorLog } from "@/core/log/ErrorLog";
import { ScreenContainer, type NoEffect, type Processor } from "@/core/mvi/ScreenContainer";
import type { DeletionMode } from "@/core/sync/Deletion";

import type { AppSettings } from "../../domain/AppSettings";
import type { ProfilesDeletion } from "../../domain/ProfilesDeletion";
import type { SettingsRepository } from "../../domain/SettingsRepository";
import { initialSettingsState, type SettingsSection, type SettingsState } from "./SettingsState";

/**
 * The settings dialog. A change is shown and put on the UI at once, then saved; not saved - it is taken
 * back. Saves go one after another, so a quick second change never loses to the first. The mode of the
 * deleted files can be given to every profile - once confirmed, not while one is synced (`SyncActivity`);
 * the cards read it anew (`Changes`).
 */
export class SettingsProcessor implements Processor<SettingsState, NoEffect> {
  readonly container = new ScreenContainer<SettingsState, NoEffect>(initialSettingsState);
  private saves: Promise<void> = Promise.resolve();
  private unsubscribe: (() => void) | null = null;

  constructor(
    private readonly repository: SettingsRepository,
    private readonly apply: (settings: AppSettings) => Promise<void>,
    private readonly profiles: ProfilesDeletion,
    private readonly profileChanges: Changes,
    private readonly activity: SyncActivity,
    private readonly errorLog: ErrorLog,
  ) {}

  start(): void {
    const lock = (profileId: string | null) =>
      this.container.reduce((s) => ({ ...s, locked: profileId !== null }));
    lock(this.activity.profileId);
    this.unsubscribe?.();
    this.unsubscribe = this.activity.subscribe(lock);
    void this.load();
  }

  stop(): void {
    this.unsubscribe?.();
    this.unsubscribe = null;
  }

  load(): Promise<void> {
    this.container.reduce((s) => ({ ...s, status: "loading" }));
    return this.container.launch(async (scope) => {
      try {
        const settings = await this.repository.get();
        scope.reduce((s) => ({ ...s, status: "ready", settings }));
      } catch (error) {
        this.errorLog.unexpected("settings.load", error);
        scope.reduce((s) => ({ ...s, status: "failed" }));
      }
    });
  }

  openSection(section: SettingsSection): void {
    this.container.reduce((s) => ({ ...s, section }));
  }

  change(patch: Partial<AppSettings>): Promise<void> {
    if (this.container.state.status !== "ready") return Promise.resolve();
    const before = this.container.state.settings;
    const after = { ...before, ...patch };

    this.container.reduce((s) => ({ ...s, settings: after, saveFailed: false }));
    this.applyLogged(after);

    this.saves = this.saves.then(() =>
      this.container.launch(async (scope) => {
        try {
          await this.repository.update(after);
        } catch (error) {
          this.errorLog.unexpected("settings.save", error);
          // Only if nothing has changed the settings since - a later change wins
          if (this.container.state.settings !== after) return;
          scope.reduce((s) => ({ ...s, settings: before, saveFailed: true }));
          this.applyLogged(before);
        }
      }),
    );
    return this.saves;
  }

  /** The mode of the deleted files; «for good» - only once confirmed. */
  changeDeletion(deletion: DeletionMode): Promise<void> {
    if (this.container.state.settings.deletion === deletion) return Promise.resolve();
    // What was given to the profiles was another mode
    this.container.reduce((s) => ({ ...s, apply: { type: "idle" } }));
    if (deletion === "permanent") {
      this.container.reduce((s) => ({ ...s, confirmingPermanent: true }));
      return Promise.resolve();
    }
    return this.change({ deletion });
  }

  confirmPermanent(): Promise<void> {
    if (!this.container.state.confirmingPermanent) return Promise.resolve();
    this.container.reduce((s) => ({ ...s, confirmingPermanent: false }));
    return this.change({ deletion: "permanent" });
  }

  cancelPermanent(): void {
    this.container.reduce((s) => ({ ...s, confirmingPermanent: false }));
  }

  /** Asks before every profile gets the mode of the settings. */
  askApplyToAll(): void {
    const { status, locked, apply } = this.container.state;
    if (status !== "ready" || locked || apply.type === "applying") return;
    this.container.reduce((s) => ({ ...s, apply: { type: "confirming" } }));
  }

  cancelApplyToAll(): void {
    if (this.container.state.apply.type !== "confirming") return;
    this.container.reduce((s) => ({ ...s, apply: { type: "idle" } }));
  }

  /** Every profile of every preset gets the mode; their versions folders stay. */
  confirmApplyToAll(): Promise<void> {
    const { apply, locked, settings } = this.container.state;
    if (apply.type !== "confirming") return Promise.resolve();
    if (locked) {
      this.container.reduce((s) => ({ ...s, apply: { type: "idle" } }));
      return Promise.resolve();
    }

    this.container.reduce((s) => ({ ...s, apply: { type: "applying" } }));
    return this.container.launch(async (scope) => {
      try {
        await this.profiles.setDeletionOfAll(settings.deletion);
        this.profileChanges.notify();
        scope.reduce((s) => ({ ...s, apply: { type: "done" } }));
      } catch (error) {
        const busy = isSyncBusy(error);
        if (!busy) this.errorLog.unexpected("settings.applyToAll", error);
        scope.reduce((s) => ({ ...s, apply: { type: "failed", busy } }));
      }
    });
  }

  private applyLogged(settings: AppSettings): void {
    this.apply(settings).catch((error: unknown) =>
      this.errorLog.unexpected("settings.apply", error),
    );
  }
}

function isSyncBusy(error: unknown): boolean {
  return (
    typeof error === "object" && error !== null && "kind" in error && error.kind === "syncBusy"
  );
}

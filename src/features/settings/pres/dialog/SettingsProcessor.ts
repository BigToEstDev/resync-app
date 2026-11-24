import type { ErrorLog } from "@/core/log/ErrorLog";
import { ScreenContainer, type NoEffect, type Processor } from "@/core/mvi/ScreenContainer";

import type { DeletionMode } from "@/core/sync/Deletion";

import type { AppSettings } from "../../domain/AppSettings";
import type { SettingsRepository } from "../../domain/SettingsRepository";
import { initialSettingsState, type SettingsSection, type SettingsState } from "./SettingsState";

/**
 * The settings dialog. A change is shown and put on the UI at once, then saved; not saved - it is taken
 * back. Saves go one after another, so a quick second change never loses to the first.
 */
export class SettingsProcessor implements Processor<SettingsState, NoEffect> {
  readonly container = new ScreenContainer<SettingsState, NoEffect>(initialSettingsState);
  private saves: Promise<void> = Promise.resolve();

  constructor(
    private readonly repository: SettingsRepository,
    private readonly apply: (settings: AppSettings) => Promise<void>,
    private readonly errorLog: ErrorLog,
  ) {}

  start(): void {
    void this.load();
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

  private applyLogged(settings: AppSettings): void {
    this.apply(settings).catch((error: unknown) =>
      this.errorLog.unexpected("settings.apply", error),
    );
  }
}

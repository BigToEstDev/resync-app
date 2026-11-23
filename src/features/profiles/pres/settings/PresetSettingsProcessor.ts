import type { SyncActivity } from "@/core/activity/SyncActivity";
import type { ErrorLog } from "@/core/log/ErrorLog";
import { ScreenContainer, type NoEffect, type Processor } from "@/core/mvi/ScreenContainer";

import { PRESETS_MAX, type Preset } from "../../domain/Preset";
import type { PresetChanges } from "../../domain/PresetChanges";
import type { PresetRepository } from "../../domain/PresetRepository";
import { failureKind, type ProfileFailureKind } from "../../domain/ProfileFailure";
import { initialPresetSettingsState, type PresetSettingsState } from "./PresetSettingsState";

/**
 * The presets in the settings: creating, renaming and deleting one - not while a profile is synced
 * (`SyncActivity`). Every change is told to the main screen (`PresetChanges`); a deleted active preset
 * gives its place to the first one there.
 */
export class PresetSettingsProcessor implements Processor<PresetSettingsState, NoEffect> {
  readonly container = new ScreenContainer<PresetSettingsState, NoEffect>(
    initialPresetSettingsState,
  );

  private unsubscribe: (() => void) | null = null;

  constructor(
    private readonly repository: PresetRepository,
    private readonly changes: PresetChanges,
    private readonly activity: SyncActivity,
    private readonly errorLog: ErrorLog,
  ) {}

  start(): void {
    this.unsubscribe?.();
    const lock = (profileId: string | null) =>
      this.container.reduce((s) => ({ ...s, locked: profileId !== null }));
    lock(this.activity.profileId);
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
        const [presets, saved] = await Promise.all([
          this.repository.list(),
          this.repository.getActive(),
        ]);
        const activeId = presets.some((p) => p.id === saved) ? saved : (presets[0]?.id ?? null);
        scope.reduce((s) => ({ ...s, status: "ready", presets, activeId }));
      } catch (error) {
        this.errorLog.unexpected("presetSettings.load", error);
        scope.reduce((s) => ({ ...s, status: "failed" }));
      }
    });
  }

  canCreate(): boolean {
    const { status, presets, locked } = this.container.state;
    return status === "ready" && !locked && presets.length < PRESETS_MAX;
  }

  /** The only preset stays. */
  canDelete(): boolean {
    const { locked, presets } = this.container.state;
    return !locked && presets.length > 1;
  }

  // The new preset

  openCreate(): void {
    if (!this.canCreate()) return;
    this.container.reduce((s) => ({ ...s, create: { name: "", submitting: false, error: null } }));
  }

  changeCreateName(name: string): void {
    this.container.reduce((s) =>
      s.create ? { ...s, create: { ...s.create, name, error: null } } : s,
    );
  }

  closeCreate(): void {
    if (this.container.state.create?.submitting) return;
    this.container.reduce((s) => ({ ...s, create: null }));
  }

  submitCreate(): Promise<void> {
    const dialog = this.container.state.create;
    if (!dialog || dialog.submitting) return Promise.resolve();
    if (dialog.name.trim() === "") {
      this.container.reduce((s) => ({ ...s, create: { ...dialog, error: "emptyName" } }));
      return Promise.resolve();
    }

    this.container.reduce((s) => ({ ...s, create: { ...dialog, submitting: true, error: null } }));
    return this.container.launch(async (scope) => {
      try {
        const preset = await this.repository.create(dialog.name);
        scope.reduce((s) => ({ ...s, presets: [...s.presets, preset], create: null }));
        this.changes.notify();
      } catch (error) {
        const kind = this.kindOf(error, "presetSettings.create");
        scope.reduce((s) => ({
          ...s,
          create: s.create && { ...s.create, submitting: false, error: kind },
        }));
      }
    });
  }

  // A new name

  openRename(preset: Preset): void {
    if (this.container.state.locked) return;
    this.container.reduce((s) => ({
      ...s,
      rename: { preset, name: preset.name, submitting: false, error: null },
    }));
  }

  changeRenameName(name: string): void {
    this.container.reduce((s) =>
      s.rename ? { ...s, rename: { ...s.rename, name, error: null } } : s,
    );
  }

  closeRename(): void {
    if (this.container.state.rename?.submitting) return;
    this.container.reduce((s) => ({ ...s, rename: null }));
  }

  /** The same name - nothing to save, the dialog just closes. */
  submitRename(): Promise<void> {
    const dialog = this.container.state.rename;
    if (!dialog || dialog.submitting) return Promise.resolve();
    const name = dialog.name.trim();
    if (name === "") {
      this.container.reduce((s) => ({ ...s, rename: { ...dialog, error: "emptyName" } }));
      return Promise.resolve();
    }
    if (name === dialog.preset.name) {
      this.container.reduce((s) => ({ ...s, rename: null }));
      return Promise.resolve();
    }

    this.container.reduce((s) => ({ ...s, rename: { ...dialog, submitting: true, error: null } }));
    return this.container.launch(async (scope) => {
      try {
        const renamed = await this.repository.rename(dialog.preset.id, name);
        scope.reduce((s) => ({
          ...s,
          presets: s.presets.map((p) => (p.id === renamed.id ? renamed : p)),
          rename: null,
        }));
        this.changes.notify();
      } catch (error) {
        const kind = this.kindOf(error, "presetSettings.rename");
        scope.reduce((s) => ({
          ...s,
          rename: s.rename && { ...s.rename, submitting: false, error: kind },
        }));
      }
    });
  }

  // Deleting

  askDelete(preset: Preset): void {
    if (!this.canDelete()) return;
    this.container.reduce((s) => ({ ...s, remove: { preset, deleting: false, error: null } }));
  }

  closeDelete(): void {
    if (this.container.state.remove?.deleting) return;
    this.container.reduce((s) => ({ ...s, remove: null }));
  }

  confirmDelete(): Promise<void> {
    const dialog = this.container.state.remove;
    if (!dialog || dialog.deleting) return Promise.resolve();

    this.container.reduce((s) => ({ ...s, remove: { ...dialog, deleting: true, error: null } }));
    return this.container.launch(async (scope) => {
      try {
        await this.repository.delete(dialog.preset.id);
      } catch (error) {
        const kind = this.kindOf(error, "presetSettings.delete");
        // Already gone - the same as deleted: the row goes away
        if (kind !== "notFound") {
          scope.reduce((s) => ({
            ...s,
            remove: s.remove && { ...s.remove, deleting: false, error: kind },
          }));
          return;
        }
      }

      scope.reduce((s) => {
        const presets = s.presets.filter((p) => p.id !== dialog.preset.id);
        const activeId = s.activeId === dialog.preset.id ? (presets[0]?.id ?? null) : s.activeId;
        return { ...s, presets, activeId, remove: null };
      });
      this.changes.notify();
    });
  }

  private kindOf(error: unknown, where: string): ProfileFailureKind {
    const kind = failureKind(error);
    if (kind === "unexpected") this.errorLog.unexpected(where, error);
    return kind;
  }
}

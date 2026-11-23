import type { SyncActivity } from "@/core/activity/SyncActivity";
import type { ErrorLog } from "@/core/log/ErrorLog";
import { ScreenContainer, type NoEffect, type Processor } from "@/core/mvi/ScreenContainer";

import { PRESETS_MAX } from "../../domain/Preset";
import { failureKind } from "../../domain/ProfileFailure";
import type { PresetChanges } from "../../domain/PresetChanges";
import type { PresetRepository } from "../../domain/PresetRepository";
import { initialPresetsState, type PresetsState } from "./PresetsState";

/**
 * The presets: loading them, switching to one and creating one - not while a profile is synced
 * (`SyncActivity`). Changed elsewhere (`PresetChanges`, the settings) - read anew. The tabs of the
 * active preset are `ProfilesProcessor`'s.
 */
export class PresetsProcessor implements Processor<PresetsState, NoEffect> {
  readonly container = new ScreenContainer<PresetsState, NoEffect>(initialPresetsState);

  private unsubscribe: (() => void)[] = [];

  constructor(
    private readonly repository: PresetRepository,
    private readonly changes: PresetChanges,
    private readonly activity: SyncActivity,
    private readonly errorLog: ErrorLog,
  ) {}

  start(): void {
    this.stop();
    const lock = (profileId: string | null) =>
      this.container.reduce((s) => ({ ...s, locked: profileId !== null }));
    lock(this.activity.profileId);
    this.unsubscribe = [
      this.activity.subscribe(lock),
      this.changes.subscribe(() => void this.refresh()),
    ];
    void this.load();
  }

  stop(): void {
    this.unsubscribe.forEach((unsubscribe) => unsubscribe());
    this.unsubscribe = [];
  }

  /**
   * Reads the presets anew with no loading look: the active one stays if it is still there, otherwise
   * the first one becomes active. Not read - the presets stay as they are, the cause is logged.
   */
  refresh(): Promise<void> {
    return this.container.launch(async (scope) => {
      try {
        const presets = await this.repository.list();
        const before = this.container.state.activeId;
        const activeId = presets.some((p) => p.id === before) ? before : (presets[0]?.id ?? null);
        scope.reduce((s) => ({ ...s, status: "ready", presets, activeId }));
        if (activeId !== null && activeId !== before) this.rememberActive(activeId);
      } catch (error) {
        this.errorLog.unexpected("presets.refresh", error);
      }
    });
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
        this.errorLog.unexpected("presets.load", error);
        scope.reduce((s) => ({ ...s, status: "failed" }));
      }
    });
  }

  select(id: string): void {
    const { activeId, locked } = this.container.state;
    if (activeId === id || locked) return;
    this.container.reduce((s) => ({ ...s, activeId: id }));
    this.rememberActive(id);
  }

  canCreate(): boolean {
    const { status, presets, locked } = this.container.state;
    return status === "ready" && !locked && presets.length < PRESETS_MAX;
  }

  openCreate(): void {
    if (!this.canCreate()) return;
    this.container.reduce((s) => ({ ...s, create: { name: "", submitting: false, error: null } }));
  }

  changeName(name: string): void {
    this.container.reduce((s) =>
      s.create ? { ...s, create: { ...s.create, name, error: null } } : s,
    );
  }

  closeCreate(): void {
    if (this.container.state.create?.submitting) return;
    this.container.reduce((s) => ({ ...s, create: null }));
  }

  /** A new preset becomes the active one - its tabs are empty, ready for the first profile. */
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
        scope.reduce((s) => ({
          ...s,
          presets: [...s.presets, preset],
          activeId: preset.id,
          create: null,
        }));
        this.rememberActive(preset.id);
      } catch (error) {
        const kind = failureKind(error);
        if (kind === "unexpected") this.errorLog.unexpected("presets.create", error);
        scope.reduce((s) => ({
          ...s,
          create: s.create && { ...s.create, submitting: false, error: kind },
        }));
      }
    });
  }

  // Losing the active preset is not worth bothering the user: logged, not shown
  private rememberActive(id: string): void {
    this.repository
      .setActive(id)
      .catch((error: unknown) => this.errorLog.unexpected("presets.setActive", error));
  }
}

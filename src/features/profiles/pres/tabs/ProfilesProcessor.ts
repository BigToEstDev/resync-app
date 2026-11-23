import type { SyncActivity } from "@/core/activity/SyncActivity";
import type { ErrorLog } from "@/core/log/ErrorLog";
import { ScreenContainer, type NoEffect, type Processor } from "@/core/mvi/ScreenContainer";

import { PROFILES_MAX, type Profile } from "../../domain/Profile";
import { failureKind } from "../../domain/ProfileFailure";
import type { ProfileRepository } from "../../domain/ProfileRepository";
import { initialProfilesState, type ProfilesState } from "./ProfilesState";

/**
 * The tabs of the profiles of one preset: loading them, switching, creating, renaming and deleting one -
 * not while a profile is synced (`SyncActivity`). Made anew for every preset.
 */
export class ProfilesProcessor implements Processor<ProfilesState, NoEffect> {
  readonly container = new ScreenContainer<ProfilesState, NoEffect>(initialProfilesState);

  private unsubscribe: (() => void) | null = null;

  constructor(
    private readonly presetId: string,
    private readonly repository: ProfileRepository,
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
        const [profiles, saved] = await Promise.all([
          this.repository.list(this.presetId),
          this.repository.getActive(this.presetId),
        ]);
        const activeId = profiles.some((p) => p.id === saved) ? saved : (profiles[0]?.id ?? null);
        scope.reduce((s) => ({ ...s, status: "ready", profiles, activeId }));
      } catch (error) {
        this.errorLog.unexpected("profiles.load", error);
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

  /** Puts the tab `id` where the tab `targetId` is - a tab dropped onto another. */
  moveTo(id: string, targetId: string): Promise<void> {
    const profiles = this.container.state.profiles;
    return this.move(
      profiles.findIndex((p) => p.id === id),
      profiles.findIndex((p) => p.id === targetId),
    );
  }

  /** Moves the tab `id` by `step` places: -1 to the left, 1 to the right - from the keyboard. */
  moveBy(id: string, step: number): Promise<void> {
    const profiles = this.container.state.profiles;
    const from = profiles.findIndex((p) => p.id === id);
    const to = Math.min(Math.max(from + step, 0), profiles.length - 1);
    return this.move(from, to);
  }

  canCreate(): boolean {
    const { status, profiles, locked } = this.container.state;
    return status === "ready" && !locked && profiles.length < PROFILES_MAX;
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
        const profile = await this.repository.create(this.presetId, dialog.name);
        scope.reduce((s) => ({
          ...s,
          profiles: [...s.profiles, profile],
          activeId: profile.id,
          create: null,
        }));
        this.rememberActive(profile.id);
      } catch (error) {
        const kind = failureKind(error);
        if (kind === "unexpected") this.errorLog.unexpected("profiles.create", error);
        scope.reduce((s) => ({
          ...s,
          create: s.create && { ...s.create, submitting: false, error: kind },
        }));
      }
    });
  }

  openRename(profile: Profile): void {
    if (this.container.state.locked) return;
    this.container.reduce((s) => ({
      ...s,
      rename: { profile, name: profile.name, submitting: false, error: null },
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
    if (name === dialog.profile.name) {
      this.container.reduce((s) => ({ ...s, rename: null }));
      return Promise.resolve();
    }

    this.container.reduce((s) => ({ ...s, rename: { ...dialog, submitting: true, error: null } }));
    return this.container.launch(async (scope) => {
      try {
        const renamed = await this.repository.rename(dialog.profile.id, name);
        scope.reduce((s) => ({
          ...s,
          profiles: s.profiles.map((p) => (p.id === renamed.id ? renamed : p)),
          rename: null,
        }));
      } catch (error) {
        const kind = failureKind(error);
        if (kind === "unexpected") this.errorLog.unexpected("profiles.rename", error);
        scope.reduce((s) => ({
          ...s,
          rename: s.rename && { ...s.rename, submitting: false, error: kind },
        }));
      }
    });
  }

  askDelete(profile: Profile): void {
    if (this.container.state.locked) return;
    this.container.reduce((s) => ({ ...s, remove: { profile, deleting: false, error: null } }));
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
        await this.repository.delete(dialog.profile.id);
      } catch (error) {
        const kind = failureKind(error);
        // Already gone - the same as deleted: the tab goes away
        if (kind !== "notFound") {
          if (kind === "unexpected") this.errorLog.unexpected("profiles.delete", error);
          scope.reduce((s) => ({
            ...s,
            remove: s.remove && { ...s.remove, deleting: false, error: kind },
          }));
          return;
        }
      }

      const before = this.container.state;
      const index = before.profiles.findIndex((p) => p.id === dialog.profile.id);
      const profiles = before.profiles.filter((p) => p.id !== dialog.profile.id);
      const activeId =
        before.activeId === dialog.profile.id
          ? (profiles[Math.min(index, profiles.length - 1)]?.id ?? null)
          : before.activeId;

      scope.reduce((s) => ({ ...s, profiles, activeId, remove: null }));
      if (activeId !== before.activeId) this.rememberActive(activeId);
    });
  }

  // The tabs move at once; the order is saved after. Not saved - they go back, and the cause is logged
  private move(from: number, to: number): Promise<void> {
    const before = this.container.state.profiles;
    if (from < 0 || to < 0 || from === to) return Promise.resolve();

    const after = [...before];
    const [moved] = after.splice(from, 1);
    after.splice(to, 0, moved);

    this.container.reduce((s) => ({ ...s, profiles: after }));
    return this.container.launch(async (scope) => {
      try {
        await this.repository.reorder(
          this.presetId,
          after.map((p) => p.id),
        );
      } catch (error) {
        this.errorLog.unexpected("profiles.reorder", error);
        // Only if nothing has changed the tabs since - a later move or a new profile wins
        scope.reduce((s) => (s.profiles === after ? { ...s, profiles: before } : s));
      }
    });
  }

  // Losing the active tab is not worth bothering the user: logged, not shown
  private rememberActive(id: string | null): void {
    this.repository
      .setActive(this.presetId, id)
      .catch((error: unknown) => this.errorLog.unexpected("profiles.setActive", error));
  }
}

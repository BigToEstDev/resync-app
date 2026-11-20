import type { ErrorLog } from "@/core/log/ErrorLog";
import { ScreenContainer, type NoEffect, type Processor } from "@/core/mvi/ScreenContainer";

import { PROFILES_MAX, type Profile } from "../../domain/Profile";
import { failureKind } from "../../domain/ProfileFailure";
import type { ProfileRepository } from "../../domain/ProfileRepository";
import { initialProfilesState, type ProfilesState } from "./ProfilesState";

/** The tabs of the profiles: loading them, switching, creating and deleting one. */
export class ProfilesProcessor implements Processor<ProfilesState, NoEffect> {
  readonly container = new ScreenContainer<ProfilesState, NoEffect>(initialProfilesState);

  constructor(
    private readonly repository: ProfileRepository,
    private readonly errorLog: ErrorLog,
  ) {}

  start(): void {
    void this.load();
  }

  load(): Promise<void> {
    this.container.reduce((s) => ({ ...s, status: "loading" }));
    return this.container.launch(async (scope) => {
      try {
        const [profiles, saved] = await Promise.all([
          this.repository.list(),
          this.repository.getActive(),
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
    if (this.container.state.activeId === id) return;
    this.container.reduce((s) => ({ ...s, activeId: id }));
    this.rememberActive(id);
  }

  canCreate(): boolean {
    const { status, profiles } = this.container.state;
    return status === "ready" && profiles.length < PROFILES_MAX;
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
        const profile = await this.repository.create(dialog.name);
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

  askDelete(profile: Profile): void {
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

  // Losing the active tab is not worth bothering the user: logged, not shown
  private rememberActive(id: string | null): void {
    this.repository
      .setActive(id)
      .catch((error: unknown) => this.errorLog.unexpected("profiles.setActive", error));
  }
}

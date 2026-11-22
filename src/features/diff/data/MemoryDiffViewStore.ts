import { DEFAULT_DIFF_VIEW, type DiffView, type DiffViewStore } from "../domain/DiffViewStore";

/** In memory only, like the diffs of the core: gone with the app. */
export class MemoryDiffViewStore implements DiffViewStore {
  private readonly views = new Map<string, DiffView>();

  get(profileId: string): DiffView {
    return this.views.get(profileId) ?? DEFAULT_DIFF_VIEW;
  }

  set(profileId: string, view: DiffView): void {
    this.views.set(profileId, view);
  }
}

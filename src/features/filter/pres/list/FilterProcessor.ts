import type { FolderPicker } from "@/core/dialog/FolderPicker";
import type { ErrorLog } from "@/core/log/ErrorLog";
import { ScreenContainer, type Processor } from "@/core/mvi/ScreenContainer";

import { filterFailureKind } from "../../domain/FilterFailure";
import type { FilterList } from "../../domain/FilterList";
import { initialFilterState, type FilterEffect, type FilterState } from "./FilterState";

/**
 * A list of folders not synced - the global filter or a profile's: a folder is added through the folder
 * dialog, taken out by its row; the core checks each one and the list is shown as it saved it. One change
 * at a time.
 */
export class FilterProcessor implements Processor<FilterState, FilterEffect> {
  readonly container = new ScreenContainer<FilterState, FilterEffect>(initialFilterState);

  constructor(
    private readonly filter: FilterList,
    private readonly folderPicker: FolderPicker,
    private readonly errorLog: ErrorLog,
  ) {}

  start(): void {
    void this.load();
  }

  load(): Promise<void> {
    this.container.reduce((s) => ({ ...s, status: "loading", error: null }));
    return this.container.launch(async (scope) => {
      try {
        const { folders, inherited, pickFrom } = await this.filter.load();
        scope.reduce((s) => ({ ...s, status: "ready", folders, inherited, pickFrom }));
      } catch (error) {
        this.errorLog.unexpected("filter.load", error);
        scope.reduce((s) => ({ ...s, status: "failed" }));
      }
    });
  }

  add(): Promise<void> {
    if (!this.idle()) return Promise.resolve();
    const from = this.container.state.pickFrom;

    this.container.reduce((s) => ({ ...s, adding: true, error: null }));
    return this.container.launch(async (scope) => {
      try {
        const chosen = await this.folderPicker.pick(from);
        if (chosen === null || !scope.isActive()) {
          scope.reduce((s) => ({ ...s, adding: false }));
          return;
        }
        const folders = await this.filter.add(chosen);
        scope.reduce((s) => ({ ...s, adding: false, folders }));
        scope.post({ type: "changed" });
      } catch (error) {
        scope.reduce((s) => ({ ...s, adding: false, error: this.refusal("filter.add", error) }));
      }
    });
  }

  remove(folder: string): Promise<void> {
    if (!this.idle()) return Promise.resolve();

    this.container.reduce((s) => ({ ...s, removing: folder, error: null }));
    return this.container.launch(async (scope) => {
      try {
        const folders = await this.filter.remove(folder);
        scope.reduce((s) => ({ ...s, removing: null, folders }));
        scope.post({ type: "changed" });
      } catch (error) {
        scope.reduce((s) => ({
          ...s,
          removing: null,
          error: this.refusal("filter.remove", error),
        }));
      }
    });
  }

  private idle(): boolean {
    const { status, adding, removing } = this.container.state;
    return status === "ready" && !adding && removing === null;
  }

  private refusal(where: string, error: unknown) {
    const kind = filterFailureKind(error);
    if (kind === "unexpected") this.errorLog.unexpected(where, error);
    return kind;
  }
}

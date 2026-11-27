import type { PathPicker } from "@/core/dialog/PathPicker";
import type { ErrorLog } from "@/core/log/ErrorLog";
import { ScreenContainer, type Processor } from "@/core/mvi/ScreenContainer";

import { filterFailureKind } from "../../domain/FilterFailure";
import type { FilterList } from "../../domain/FilterList";
import { rulesOf, type RuleKind } from "../../domain/FilterRules";
import { initialFilterState, type FilterEffect, type FilterState } from "./FilterState";

/** Where a new rule comes from: the dialog of a path, or the mask typed. */
export type RuleSource = { type: "picker"; picker: PathPicker } | { type: "typed" };

/**
 * One list of a filter - the global one or a profile's - of the rules of `kind`: a folder or a file is
 * added through its dialog, a mask - as typed; a rule is taken out by its row. The core checks each one
 * and the list is shown as it saved it. One change at a time.
 */
export class FilterProcessor implements Processor<FilterState, FilterEffect> {
  readonly container = new ScreenContainer<FilterState, FilterEffect>(initialFilterState);

  constructor(
    private readonly filter: FilterList,
    private readonly kind: RuleKind,
    private readonly source: RuleSource,
    private readonly errorLog: ErrorLog,
  ) {}

  start(): void {
    void this.load();
  }

  load(): Promise<void> {
    this.container.reduce((s) => ({ ...s, status: "loading", error: null }));
    return this.container.launch(async (scope) => {
      try {
        const { rules, inherited, pickFrom } = await this.filter.load();
        scope.reduce((s) => ({
          ...s,
          status: "ready",
          items: rulesOf(rules, this.kind),
          inherited: rulesOf(inherited, this.kind),
          pickFrom,
        }));
      } catch (error) {
        this.errorLog.unexpected("filter.load", error);
        scope.reduce((s) => ({ ...s, status: "failed" }));
      }
    });
  }

  /** The mask typed changed; the refusal of the last one goes. */
  setDraft(draft: string): void {
    this.container.reduce((s) => ({ ...s, draft, error: null }));
  }

  add(): Promise<void> {
    if (!this.idle()) return Promise.resolve();
    const { pickFrom, draft } = this.container.state;
    const source = this.source;
    if (source.type === "typed" && draft.trim() === "") return Promise.resolve();

    this.container.reduce((s) => ({ ...s, adding: true, error: null }));
    return this.container.launch(async (scope) => {
      try {
        const value = source.type === "picker" ? await source.picker.pick(pickFrom) : draft;
        if (value === null || !scope.isActive()) {
          scope.reduce((s) => ({ ...s, adding: false }));
          return;
        }
        const rules = await this.filter.add(this.kind, value);
        scope.reduce((s) => ({
          ...s,
          adding: false,
          draft: "",
          items: rulesOf(rules, this.kind),
        }));
        scope.post({ type: "changed" });
      } catch (error) {
        scope.reduce((s) => ({ ...s, adding: false, error: this.refusal("filter.add", error) }));
      }
    });
  }

  remove(item: string): Promise<void> {
    if (!this.idle()) return Promise.resolve();

    this.container.reduce((s) => ({ ...s, removing: item, error: null }));
    return this.container.launch(async (scope) => {
      try {
        const rules = await this.filter.remove(this.kind, item);
        scope.reduce((s) => ({ ...s, removing: null, items: rulesOf(rules, this.kind) }));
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

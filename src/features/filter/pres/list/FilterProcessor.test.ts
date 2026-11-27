import { describe, expect, it } from "vitest";

import type { PathPicker } from "@/core/dialog/PathPicker";
import type { ErrorLog } from "@/core/log/ErrorLog";

import { FilterFailure } from "../../domain/FilterFailure";
import type { FilterList, FilterView } from "../../domain/FilterList";
import { EMPTY_RULES, rulesOf, type FilterRules, type RuleKind } from "../../domain/FilterRules";
import { FilterProcessor, type RuleSource } from "./FilterProcessor";

const silentLog: ErrorLog = { unexpected: () => {} };

/** A filter in memory, with the checks of the core: no rule twice, a mask is a name. */
class FakeFilter implements FilterList {
  rules: FilterRules = EMPTY_RULES;
  added: [RuleKind, string][] = [];

  constructor(
    private readonly inherited: FilterRules = EMPTY_RULES,
    private readonly pickFrom: string | null = null,
  ) {}

  load = async (): Promise<FilterView> => ({
    rules: this.rules,
    inherited: this.inherited,
    pickFrom: this.pickFrom,
  });

  add = async (kind: RuleKind, value: string) => {
    if (rulesOf(this.rules, kind).includes(value)) throw new FilterFailure("filterDuplicate");
    if (kind === "mask" && value.includes("/")) throw new FilterFailure("filterInvalidMask");
    this.added.push([kind, value]);
    this.rules = this.with(kind, [...rulesOf(this.rules, kind), value]);
    return this.rules;
  };

  remove = async (kind: RuleKind, value: string) => {
    this.rules = this.with(
      kind,
      rulesOf(this.rules, kind).filter((v) => v !== value),
    );
    return this.rules;
  };

  private with(kind: RuleKind, list: string[]): FilterRules {
    const key = kind === "folder" ? "folders" : kind === "file" ? "files" : "masks";
    return { ...this.rules, [key]: list };
  }
}

/** Answers the next dialog with `answer`: a path, or `null` - cancelled. */
class FakePicker implements PathPicker {
  answer: string | null = null;
  from: string | null | undefined;

  pick = async (from: string | null) => {
    this.from = from;
    return this.answer;
  };
}

async function started(filter: FakeFilter, kind: RuleKind = "folder", picker = new FakePicker()) {
  const source: RuleSource = kind === "mask" ? { type: "typed" } : { type: "picker", picker };
  const processor = new FilterProcessor(filter, kind, source, silentLog);
  processor.container.attach();
  const effects: unknown[] = [];
  processor.container.subscribe((effect) => effects.push(effect));
  await processor.load();
  return { processor, picker, effects };
}

describe("FilterProcessor", () => {
  it("loads the rules of its kind, the inherited ones and where the dialog opens", async () => {
    const filter = new FakeFilter({ ...EMPTY_RULES, files: ["/data/x.txt"] }, "/data");
    filter.rules = { folders: ["a"], files: ["b.txt"], masks: ["*.tmp"] };
    const { processor } = await started(filter, "file");
    expect(processor.container.state).toMatchObject({
      status: "ready",
      items: ["b.txt"],
      inherited: ["/data/x.txt"],
      pickFrom: "/data",
    });
  });

  it("adds the chosen path, the dialog opens where told", async () => {
    const filter = new FakeFilter(EMPTY_RULES, "/data");
    const picker = new FakePicker();
    picker.answer = "/data/notes.txt";
    const { processor, effects } = await started(filter, "file", picker);

    await processor.add();

    expect(picker.from).toBe("/data");
    expect(filter.added).toEqual([["file", "/data/notes.txt"]]);
    expect(processor.container.state).toMatchObject({ adding: false, items: ["/data/notes.txt"] });
    expect(effects).toEqual([{ type: "changed" }]);
  });

  it("adds nothing when the dialog is cancelled", async () => {
    const filter = new FakeFilter();
    const { processor, effects } = await started(filter);

    await processor.add();

    expect(processor.container.state).toMatchObject({ adding: false, items: [] });
    expect(effects).toEqual([]);
  });

  it("adds the mask typed and clears it", async () => {
    const filter = new FakeFilter();
    const { processor, effects } = await started(filter, "mask");

    processor.setDraft("*.tmp");
    await processor.add();

    expect(filter.added).toEqual([["mask", "*.tmp"]]);
    expect(processor.container.state).toMatchObject({ items: ["*.tmp"], draft: "" });
    expect(effects).toEqual([{ type: "changed" }]);
  });

  it("adds no empty mask; a refused one stays typed until changed", async () => {
    const filter = new FakeFilter();
    const { processor } = await started(filter, "mask");

    processor.setDraft("  ");
    await processor.add();
    expect(filter.added).toEqual([]);

    processor.setDraft("a/*.tmp");
    await processor.add();
    expect(processor.container.state).toMatchObject({
      draft: "a/*.tmp",
      error: "filterInvalidMask",
    });

    processor.setDraft("*.tmp");
    expect(processor.container.state.error).toBeNull();
  });

  it("shows a refusal and keeps the list", async () => {
    const filter = new FakeFilter();
    filter.rules = { ...EMPTY_RULES, folders: ["/a"] };
    const picker = new FakePicker();
    picker.answer = "/a";
    const { processor, effects } = await started(filter, "folder", picker);

    await processor.add();

    expect(processor.container.state).toMatchObject({
      adding: false,
      items: ["/a"],
      error: "filterDuplicate",
    });
    expect(effects).toEqual([]);
  });

  it("removes a rule of its kind", async () => {
    const filter = new FakeFilter();
    filter.rules = { folders: ["/a"], files: [], masks: ["*.tmp", "*.bak"] };
    const { processor, effects } = await started(filter, "mask");

    await processor.remove("*.tmp");

    expect(processor.container.state).toMatchObject({ removing: null, items: ["*.bak"] });
    expect(filter.rules.folders).toEqual(["/a"]);
    expect(effects).toEqual([{ type: "changed" }]);
  });

  it("does one change at a time", async () => {
    const filter = new FakeFilter();
    filter.rules = { ...EMPTY_RULES, folders: ["/a"] };
    const picker = new FakePicker();
    picker.answer = "/b";
    const { processor } = await started(filter, "folder", picker);

    const adding = processor.add();
    await processor.remove("/a");
    await adding;

    expect(filter.rules.folders).toEqual(["/a", "/b"]);
  });
});

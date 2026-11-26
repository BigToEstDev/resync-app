import { describe, expect, it } from "vitest";

import type { FolderPicker } from "@/core/dialog/FolderPicker";
import type { ErrorLog } from "@/core/log/ErrorLog";

import { FilterFailure } from "../../domain/FilterFailure";
import type { FilterFolders, FilterList } from "../../domain/FilterList";
import { FilterProcessor } from "./FilterProcessor";

const silentLog: ErrorLog = { unexpected: () => {} };

/** A filter in memory, with the check of the core: no folder twice. */
class FakeFilter implements FilterList {
  folders: string[] = [];

  constructor(
    private readonly inherited: string[] = [],
    private readonly pickFrom: string | null = null,
  ) {}

  load = async (): Promise<FilterFolders> => ({
    folders: this.folders,
    inherited: this.inherited,
    pickFrom: this.pickFrom,
  });

  add = async (folder: string) => {
    if (this.folders.includes(folder)) throw new FilterFailure("filterDuplicate");
    this.folders = [...this.folders, folder];
    return this.folders;
  };

  remove = async (folder: string) => {
    this.folders = this.folders.filter((f) => f !== folder);
    return this.folders;
  };
}

/** Answers the next dialog with `answer`: a folder, or `null` - cancelled. */
class FakePicker implements FolderPicker {
  answer: string | null = null;
  from: string | null | undefined;

  pick = async (from: string | null) => {
    this.from = from;
    return this.answer;
  };
}

async function started(filter: FakeFilter, picker = new FakePicker()) {
  const processor = new FilterProcessor(filter, picker, silentLog);
  processor.container.attach();
  const effects: unknown[] = [];
  processor.container.subscribe((effect) => effects.push(effect));
  await processor.load();
  return { processor, picker, effects };
}

describe("FilterProcessor", () => {
  it("loads the folders, the inherited ones and where the dialog opens", async () => {
    const filter = new FakeFilter(["/data/cache"], "/data");
    filter.folders = ["a"];
    const { processor } = await started(filter);
    expect(processor.container.state).toMatchObject({
      status: "ready",
      folders: ["a"],
      inherited: ["/data/cache"],
      pickFrom: "/data",
    });
  });

  it("adds the chosen folder, the dialog opens where told", async () => {
    const filter = new FakeFilter([], "/data");
    const picker = new FakePicker();
    picker.answer = "/data/cache";
    const { processor, effects } = await started(filter, picker);

    await processor.add();

    expect(picker.from).toBe("/data");
    expect(processor.container.state).toMatchObject({ adding: false, folders: ["/data/cache"] });
    expect(effects).toEqual([{ type: "changed" }]);
  });

  it("adds nothing when the dialog is cancelled", async () => {
    const filter = new FakeFilter();
    const { processor, effects } = await started(filter);

    await processor.add();

    expect(processor.container.state).toMatchObject({ adding: false, folders: [] });
    expect(effects).toEqual([]);
  });

  it("shows a refusal and keeps the list", async () => {
    const filter = new FakeFilter();
    filter.folders = ["/a"];
    const picker = new FakePicker();
    picker.answer = "/a";
    const { processor, effects } = await started(filter, picker);

    await processor.add();

    expect(processor.container.state).toMatchObject({
      adding: false,
      folders: ["/a"],
      error: "filterDuplicate",
    });
    expect(effects).toEqual([]);
  });

  it("removes a folder", async () => {
    const filter = new FakeFilter();
    filter.folders = ["/a", "/b"];
    const { processor, effects } = await started(filter);

    await processor.remove("/a");

    expect(processor.container.state).toMatchObject({ removing: null, folders: ["/b"] });
    expect(effects).toEqual([{ type: "changed" }]);
  });

  it("does one change at a time", async () => {
    const filter = new FakeFilter();
    filter.folders = ["/a"];
    const picker = new FakePicker();
    picker.answer = "/b";
    const { processor } = await started(filter, picker);

    const adding = processor.add();
    await processor.remove("/a");
    await adding;

    expect(filter.folders).toEqual(["/a", "/b"]);
  });
});

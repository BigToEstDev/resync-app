import { describe, expect, it } from "vitest";

import { MemorySyncActivity } from "@/core/activity/SyncActivity";
import type { ErrorLog } from "@/core/log/ErrorLog";

import { MemoryPresetChanges } from "../../domain/PresetChanges";
import { FakePresetRepository, preset } from "../../testing/FakePresetRepository";
import { PresetSettingsProcessor } from "./PresetSettingsProcessor";

const silentLog: ErrorLog = { unexpected: () => {} };

async function started(
  repository: FakePresetRepository,
  activity = new MemorySyncActivity(),
): Promise<{ processor: PresetSettingsProcessor; changed: () => number }> {
  const changes = new MemoryPresetChanges();
  let count = 0;
  changes.subscribe(() => count++);
  const processor = new PresetSettingsProcessor(repository, changes, activity, silentLog);
  processor.container.attach();
  processor.start();
  await processor.load();
  return { processor, changed: () => count };
}

describe("PresetSettingsProcessor", () => {
  it("lists the presets and marks the active one", async () => {
    const repository = new FakePresetRepository([preset("a"), preset("b")]);
    repository.active = "b";
    const { processor } = await started(repository);

    expect(processor.container.state).toMatchObject({ status: "ready", activeId: "b" });
    expect(processor.container.state.presets.map((p) => p.id)).toEqual(["a", "b"]);
  });

  it("creates a preset and tells the main screen", async () => {
    const { processor, changed } = await started(new FakePresetRepository());

    processor.openCreate();
    processor.changeCreateName("Work");
    await processor.submitCreate();

    expect(processor.container.state.create).toBeNull();
    expect(processor.container.state.presets.map((p) => p.name)).toEqual([
      "Preset default",
      "Work",
    ]);
    expect(changed()).toBe(1);
  });

  it("renames a preset; the same name saves nothing", async () => {
    const repository = new FakePresetRepository([preset("a"), preset("b")]);
    const { processor, changed } = await started(repository);

    processor.openRename(processor.container.state.presets[0]);
    processor.changeRenameName(" Preset a ");
    await processor.submitRename();
    expect(processor.container.state.rename).toBeNull();
    expect(changed()).toBe(0);

    processor.openRename(processor.container.state.presets[0]);
    processor.changeRenameName("Home");
    await processor.submitRename();
    expect(processor.container.state.presets[0].name).toBe("Home");
    expect(changed()).toBe(1);
  });

  it("a refused name keeps the rename open and shows why", async () => {
    const { processor } = await started(new FakePresetRepository([preset("a"), preset("b")]));

    processor.openRename(processor.container.state.presets[1]);
    processor.changeRenameName("PRESET A");
    await processor.submitRename();

    expect(processor.container.state.rename).toMatchObject({
      submitting: false,
      error: "duplicateName",
    });
  });

  it("deletes the active preset: the first one becomes active", async () => {
    const repository = new FakePresetRepository([preset("a"), preset("b")]);
    repository.active = "b";
    const { processor, changed } = await started(repository);

    processor.askDelete(processor.container.state.presets[1]);
    await processor.confirmDelete();

    expect(processor.container.state).toMatchObject({ activeId: "a", remove: null });
    expect(processor.container.state.presets.map((p) => p.id)).toEqual(["a"]);
    expect(changed()).toBe(1);
  });

  it("the only preset is not deleted", async () => {
    const { processor } = await started(new FakePresetRepository());

    expect(processor.canDelete()).toBe(false);
    processor.askDelete(processor.container.state.presets[0]);
    expect(processor.container.state.remove).toBeNull();
  });

  it("waits while a profile is synced: nothing is created, renamed or deleted", async () => {
    const activity = new MemorySyncActivity();
    const { processor } = await started(
      new FakePresetRepository([preset("a"), preset("b")]),
      activity,
    );
    const [first] = processor.container.state.presets;

    activity.begin("profile");
    processor.openCreate();
    processor.openRename(first);
    processor.askDelete(first);

    expect(processor.container.state).toMatchObject({
      locked: true,
      create: null,
      rename: null,
      remove: null,
    });
  });
});

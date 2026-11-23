import { describe, expect, it } from "vitest";

import { MemorySyncActivity } from "@/core/activity/SyncActivity";
import type { ErrorLog } from "@/core/log/ErrorLog";

import { PRESETS_MAX } from "../../domain/Preset";
import { MemoryPresetChanges } from "../../domain/PresetChanges";
import { FakePresetRepository as FakeRepository, preset } from "../../testing/FakePresetRepository";
import { PresetsProcessor } from "./PresetsProcessor";

const silentLog: ErrorLog = { unexpected: () => {} };

async function started(
  repository: FakeRepository,
  activity = new MemorySyncActivity(),
  changes = new MemoryPresetChanges(),
): Promise<PresetsProcessor> {
  const processor = new PresetsProcessor(repository, changes, activity, silentLog);
  processor.container.attach();
  processor.start();
  await processor.load();
  return processor;
}

describe("PresetsProcessor", () => {
  it("restores the saved active preset, or falls back to the first", async () => {
    const repository = new FakeRepository([preset("a"), preset("b")]);
    repository.active = "b";
    expect((await started(repository)).container.state).toMatchObject({
      status: "ready",
      activeId: "b",
    });

    repository.active = "deleted";
    expect((await started(repository)).container.state.activeId).toBe("a");
  });

  it("switches the preset and remembers it", async () => {
    const repository = new FakeRepository([preset("a"), preset("b")]);
    const processor = await started(repository);

    processor.select("b");

    expect(processor.container.state.activeId).toBe("b");
    expect(repository.active).toBe("b");
  });

  it("creates a preset and switches to it", async () => {
    const repository = new FakeRepository();
    const processor = await started(repository);

    processor.openCreate();
    processor.changeName(" Work ");
    await processor.submitCreate();

    const { presets, activeId, create } = processor.container.state;
    expect(create).toBeNull();
    expect(presets.map((p) => p.name)).toEqual(["Preset default", "Work"]);
    expect(activeId).toBe(presets[1].id);
    expect(repository.active).toBe(presets[1].id);
  });

  it("a refused name keeps the dialog and shows why", async () => {
    const processor = await started(new FakeRepository());

    processor.openCreate();
    processor.changeName("preset DEFAULT");
    await processor.submitCreate();
    expect(processor.container.state.create).toMatchObject({
      submitting: false,
      error: "duplicateName",
    });

    processor.changeName(" ");
    await processor.submitCreate();
    expect(processor.container.state.create?.error).toBe("emptyName");
  });

  it("creates no more than the limit", async () => {
    const all = Array.from({ length: PRESETS_MAX }, (_, i) => preset(String(i)));
    const processor = await started(new FakeRepository(all));

    expect(processor.canCreate()).toBe(false);
    processor.openCreate();
    expect(processor.container.state.create).toBeNull();
  });

  it("reads the presets anew when they are changed elsewhere", async () => {
    const repository = new FakeRepository([preset("a"), preset("b")]);
    const changes = new MemoryPresetChanges();
    const processor = await started(repository, undefined, changes);
    processor.select("b");

    await repository.rename("a", "Home");
    changes.notify();
    await processor.refresh();

    expect(processor.container.state.presets.map((p) => p.name)).toEqual(["Home", "Preset b"]);
    expect(processor.container.state.activeId).toBe("b");
  });

  it("a deleted active preset gives its place to the first", async () => {
    const repository = new FakeRepository([preset("a"), preset("b")]);
    const processor = await started(repository);
    processor.select("b");

    await repository.delete("b");
    await processor.refresh();

    expect(processor.container.state.activeId).toBe("a");
    expect(repository.active).toBe("a");
  });

  it("waits while a profile is synced: no switch, no new preset", async () => {
    const activity = new MemorySyncActivity();
    const processor = await started(new FakeRepository([preset("a"), preset("b")]), activity);

    activity.begin("profile");
    processor.select("b");
    processor.openCreate();

    expect(processor.container.state).toMatchObject({ locked: true, activeId: "a", create: null });

    activity.end("profile");
    processor.select("b");
    expect(processor.container.state).toMatchObject({ locked: false, activeId: "b" });
  });
});

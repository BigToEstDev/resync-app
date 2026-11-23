import { describe, expect, it } from "vitest";

import { MemorySyncActivity } from "@/core/activity/SyncActivity";
import type { ErrorLog } from "@/core/log/ErrorLog";

import { PRESETS_MAX, type Preset } from "../../domain/Preset";
import { ProfileFailure } from "../../domain/ProfileFailure";
import type { PresetRepository } from "../../domain/PresetRepository";
import { PresetsProcessor } from "./PresetsProcessor";

const silentLog: ErrorLog = { unexpected: () => {} };

function preset(id: string): Preset {
  return { id, name: `Preset ${id}`, createdAt: "2026-11-20T00:00:00Z" };
}

/** The presets in memory, with the rules of the core that the UI relies on. */
class FakeRepository implements PresetRepository {
  active: string | null = null;
  private nextId = 100;

  constructor(public presets: Preset[] = [preset("default")]) {}

  list = async () => [...this.presets];
  getActive = async () => this.active;
  setActive = async (id: string) => {
    this.active = id;
  };

  create = async (name: string) => {
    if (this.presets.some((p) => p.name.toLowerCase() === name.trim().toLowerCase())) {
      throw new ProfileFailure("duplicateName");
    }
    const created = { ...preset(String(this.nextId++)), name: name.trim() };
    this.presets.push(created);
    return created;
  };
}

async function started(
  repository: FakeRepository,
  activity = new MemorySyncActivity(),
): Promise<PresetsProcessor> {
  const processor = new PresetsProcessor(repository, activity, silentLog);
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

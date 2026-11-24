import { describe, expect, it } from "vitest";

import { MemorySyncActivity } from "@/core/activity/SyncActivity";
import type { ErrorLog } from "@/core/log/ErrorLog";

import { PROFILES_MAX, type Profile } from "../../domain/Profile";
import { ProfileFailure } from "../../domain/ProfileFailure";
import type { ProfileRepository } from "../../domain/ProfileRepository";
import { ProfilesProcessor } from "./ProfilesProcessor";

const silentLog: ErrorLog = { unexpected: () => {} };

const PRESET = "preset";

function profile(id: string): Profile {
  return { id, presetId: PRESET, name: `Profile ${id}`, createdAt: "2026-11-20T00:00:00Z" };
}

// The processor works in its own preset only
function ownPreset(presetId: string): void {
  if (presetId !== PRESET) throw new ProfileFailure("notFound");
}

/** The profiles in memory, with the rules of the core that the UI relies on. */
class FakeRepository implements ProfileRepository {
  active: string | null = null;
  failDelete: ProfileFailure | null = null;
  failReorder = false;
  order: string[] = [];
  private nextId = 100;

  setDeletionOfAll = async () => {};

  reorder = async (presetId: string, ids: string[]) => {
    ownPreset(presetId);
    if (this.failReorder) throw new ProfileFailure("unexpected");
    this.order = ids;
  };

  constructor(public profiles: Profile[] = []) {}

  list = async (presetId: string) => {
    ownPreset(presetId);
    return [...this.profiles];
  };
  getActive = async (presetId: string) => {
    ownPreset(presetId);
    return this.active;
  };
  setActive = async (presetId: string, id: string | null) => {
    ownPreset(presetId);
    this.active = id;
  };

  create = async (presetId: string, name: string) => {
    ownPreset(presetId);
    if (this.profiles.some((p) => p.name.toLowerCase() === name.trim().toLowerCase())) {
      throw new ProfileFailure("duplicateName");
    }
    const created = { ...profile(String(this.nextId++)), name: name.trim() };
    this.profiles.push(created);
    return created;
  };

  rename = async (id: string, name: string) => {
    const trimmed = name.trim();
    const taken = this.profiles.some(
      (p) => p.id !== id && p.name.toLowerCase() === trimmed.toLowerCase(),
    );
    if (taken) throw new ProfileFailure("duplicateName");
    const index = this.profiles.findIndex((p) => p.id === id);
    if (index < 0) throw new ProfileFailure("notFound");
    this.profiles[index] = { ...this.profiles[index], name: trimmed };
    return this.profiles[index];
  };

  delete = async (id: string) => {
    if (this.failDelete) throw this.failDelete;
    this.profiles = this.profiles.filter((p) => p.id !== id);
  };
}

async function started(
  repository: FakeRepository,
  activity = new MemorySyncActivity(),
): Promise<ProfilesProcessor> {
  const processor = new ProfilesProcessor(PRESET, repository, activity, silentLog);
  processor.container.attach();
  processor.start();
  await processor.load();
  return processor;
}

describe("ProfilesProcessor", () => {
  it("starts with no tabs when there are no profiles", async () => {
    const processor = await started(new FakeRepository());
    expect(processor.container.state).toMatchObject({
      status: "ready",
      profiles: [],
      activeId: null,
    });
  });

  it("restores the saved active tab, or falls back to the first", async () => {
    const repository = new FakeRepository([profile("a"), profile("b")]);
    repository.active = "b";
    expect((await started(repository)).container.state.activeId).toBe("b");

    repository.active = "deleted";
    expect((await started(repository)).container.state.activeId).toBe("a");
  });

  it("creates a profile, makes it active and remembers it", async () => {
    const repository = new FakeRepository([profile("a")]);
    const processor = await started(repository);

    processor.openCreate();
    processor.changeName("Docs");
    await processor.submitCreate();

    const state = processor.container.state;
    expect(state.create).toBeNull();
    expect(state.profiles.map((p) => p.name)).toEqual(["Profile a", "Docs"]);
    expect(state.activeId).toBe(repository.active);
  });

  it("keeps the dialog open with the reason of a refused name", async () => {
    const processor = await started(new FakeRepository([profile("a")]));

    processor.openCreate();
    processor.changeName("   ");
    await processor.submitCreate();
    expect(processor.container.state.create?.error).toBe("emptyName");

    processor.changeName("profile A");
    await processor.submitCreate();
    expect(processor.container.state.create).toMatchObject({
      submitting: false,
      error: "duplicateName",
    });
  });

  it("does not open the dialog at the limit", async () => {
    const all = Array.from({ length: PROFILES_MAX }, (_, i) => profile(String(i)));
    const processor = await started(new FakeRepository(all));

    processor.openCreate();
    expect(processor.canCreate()).toBe(false);
    expect(processor.container.state.create).toBeNull();
  });

  it("deleting the active tab activates its neighbour", async () => {
    const repository = new FakeRepository([profile("a"), profile("b"), profile("c")]);
    repository.active = "c";
    const processor = await started(repository);

    processor.askDelete(profile("c"));
    await processor.confirmDelete();

    expect(processor.container.state).toMatchObject({ activeId: "b", remove: null });
    expect(repository.active).toBe("b");
  });

  it("a profile already gone is removed like a deleted one", async () => {
    const repository = new FakeRepository([profile("a")]);
    repository.failDelete = new ProfileFailure("notFound");
    const processor = await started(repository);

    processor.askDelete(profile("a"));
    await processor.confirmDelete();

    expect(processor.container.state).toMatchObject({ profiles: [], activeId: null, remove: null });
  });

  it("a failed delete keeps the tab and shows why", async () => {
    const repository = new FakeRepository([profile("a")]);
    repository.failDelete = new ProfileFailure("unexpected");
    const processor = await started(repository);

    processor.askDelete(profile("a"));
    await processor.confirmDelete();

    expect(processor.container.state.profiles).toHaveLength(1);
    expect(processor.container.state.remove).toMatchObject({
      deleting: false,
      error: "unexpected",
    });
  });
  it("moves a dropped tab to the place of the target and saves the order", async () => {
    const repository = new FakeRepository([profile("a"), profile("b"), profile("c")]);
    const processor = await started(repository);

    await processor.moveTo("a", "c");

    const ids = processor.container.state.profiles.map((p) => p.id);
    expect(ids).toEqual(["b", "c", "a"]);
    expect(repository.order).toEqual(["b", "c", "a"]);
  });

  it("moves a tab by a step from the keyboard, not past the ends", async () => {
    const repository = new FakeRepository([profile("a"), profile("b")]);
    const processor = await started(repository);

    await processor.moveBy("a", -1);
    expect(repository.order).toEqual([]);

    await processor.moveBy("a", 1);
    expect(processor.container.state.profiles.map((p) => p.id)).toEqual(["b", "a"]);
  });

  it("puts the tabs back when the order is not saved", async () => {
    const repository = new FakeRepository([profile("a"), profile("b")]);
    repository.failReorder = true;
    const processor = await started(repository);

    await processor.moveTo("b", "a");

    expect(processor.container.state.profiles.map((p) => p.id)).toEqual(["a", "b"]);
  });

  it("renames a profile: the tab gets the new name", async () => {
    const repository = new FakeRepository([profile("a"), profile("b")]);
    const processor = await started(repository);

    processor.openRename(processor.container.state.profiles[0]);
    expect(processor.container.state.rename).toMatchObject({ name: "Profile a" });
    processor.changeRenameName(" Docs ");
    await processor.submitRename();

    expect(processor.container.state.rename).toBeNull();
    expect(processor.container.state.profiles.map((p) => p.name)).toEqual(["Docs", "Profile b"]);
    expect(repository.profiles[0].name).toBe("Docs");
  });

  it("the same name closes the rename with nothing saved", async () => {
    const repository = new FakeRepository([profile("a")]);
    repository.rename = async () => {
      throw new Error("must not be called");
    };
    const processor = await started(repository);

    processor.openRename(processor.container.state.profiles[0]);
    processor.changeRenameName(" Profile a ");
    await processor.submitRename();

    expect(processor.container.state.rename).toBeNull();
  });

  it("a refused rename keeps the dialog and shows why", async () => {
    const repository = new FakeRepository([profile("a"), profile("b")]);
    const processor = await started(repository);

    processor.openRename(processor.container.state.profiles[1]);
    processor.changeRenameName("profile A");
    await processor.submitRename();

    expect(processor.container.state.rename).toMatchObject({
      submitting: false,
      error: "duplicateName",
    });
    expect(processor.container.state.profiles[1].name).toBe("Profile b");

    processor.changeRenameName("  ");
    await processor.submitRename();
    expect(processor.container.state.rename?.error).toBe("emptyName");
  });

  it("waits while a profile is synced: no switch, no new profile, no delete", async () => {
    const repository = new FakeRepository();
    await repository.create(PRESET, "a");
    await repository.create(PRESET, "b");
    const activity = new MemorySyncActivity();
    const processor = await started(repository, activity);
    const [first, second] = processor.container.state.profiles;

    activity.begin(first.id);
    processor.select(second.id);
    processor.openCreate();
    processor.askDelete(second);
    processor.openRename(first);

    expect(processor.container.state).toMatchObject({
      locked: true,
      activeId: first.id,
      create: null,
      rename: null,
      remove: null,
    });
    expect(processor.canCreate()).toBe(false);

    activity.end(first.id);
    processor.select(second.id);
    expect(processor.container.state).toMatchObject({ locked: false, activeId: second.id });
  });
});

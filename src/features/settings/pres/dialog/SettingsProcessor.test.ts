import { describe, expect, it } from "vitest";

import { MemorySyncActivity } from "@/core/activity/SyncActivity";
import { MemoryChanges } from "@/core/changes/Changes";
import type { ErrorLog } from "@/core/log/ErrorLog";
import type { DeletionMode } from "@/core/sync/Deletion";

import { DEFAULT_SETTINGS, type AppSettings } from "../../domain/AppSettings";
import type { ProfilesDeletion } from "../../domain/ProfilesDeletion";
import type { SettingsRepository } from "../../domain/SettingsRepository";
import { SettingsProcessor } from "./SettingsProcessor";

const silentLog: ErrorLog = { unexpected: () => {} };

class FakeRepository implements SettingsRepository {
  saved: AppSettings[] = [];
  failSave = false;

  constructor(public settings: AppSettings = DEFAULT_SETTINGS) {}

  get = async () => this.settings;

  update = async (settings: AppSettings) => {
    if (this.failSave) throw new Error("disk is full");
    this.settings = settings;
    this.saved.push(settings);
    return settings;
  };
}

/** Remembers the modes given to all; `fail` - what it fails with. */
class FakeProfiles implements ProfilesDeletion {
  given: DeletionMode[] = [];
  fail: unknown = null;

  setDeletionOfAll = async (deletion: DeletionMode) => {
    if (this.fail) throw this.fail;
    this.given.push(deletion);
  };
}

async function started(repository: FakeRepository, activity = new MemorySyncActivity()) {
  const applied: AppSettings[] = [];
  const profiles = new FakeProfiles();
  const changes = new MemoryChanges();
  let notified = 0;
  changes.subscribe(() => notified++);
  const processor = new SettingsProcessor(
    repository,
    async (settings) => {
      applied.push(settings);
    },
    profiles,
    changes,
    activity,
    silentLog,
  );
  processor.container.attach();
  processor.start();
  await processor.load();
  return { processor, applied, profiles, notified: () => notified };
}

describe("SettingsProcessor", () => {
  it("loads the settings on the appearance section", async () => {
    const saved: AppSettings = {
      theme: "light",
      language: "ru",
      deletion: "versioning",
      versionNaming: "timestampFile",
      massDeletionWarning: false,
    };
    const { processor } = await started(new FakeRepository(saved));
    expect(processor.container.state).toMatchObject({
      status: "ready",
      section: "appearance",
      settings: saved,
    });
  });

  it("applies a change at once and saves it", async () => {
    const repository = new FakeRepository();
    const { processor, applied } = await started(repository);

    await processor.change({ theme: "system" });

    expect(applied).toEqual([{ ...DEFAULT_SETTINGS, theme: "system" }]);
    expect(repository.saved).toEqual([{ ...DEFAULT_SETTINGS, theme: "system" }]);
  });

  it("saves quick changes one after another, the last one wins", async () => {
    const repository = new FakeRepository();
    const { processor } = await started(repository);

    void processor.change({ theme: "light" });
    await processor.change({ language: "en" });

    expect(repository.settings).toEqual({ ...DEFAULT_SETTINGS, theme: "light", language: "en" });
  });

  it("takes back a change that was not saved", async () => {
    const repository = new FakeRepository();
    repository.failSave = true;
    const { processor, applied } = await started(repository);

    await processor.change({ language: "ru" });

    expect(processor.container.state).toMatchObject({
      settings: DEFAULT_SETTINGS,
      saveFailed: true,
    });
    expect(applied[applied.length - 1]).toEqual(DEFAULT_SETTINGS);
  });
  it("asks before the files are deleted for good; a cancel keeps the mode", async () => {
    const repository = new FakeRepository();
    const { processor } = await started(repository);

    await processor.changeDeletion("permanent");
    expect(processor.container.state.confirmingPermanent).toBe(true);
    expect(repository.saved).toEqual([]);

    processor.cancelPermanent();
    expect(processor.container.state).toMatchObject({
      confirmingPermanent: false,
      settings: { deletion: "trash" },
    });
    expect(repository.saved).toEqual([]);
  });

  it("saves the confirmed «for good»; the other modes and the naming - at once", async () => {
    const repository = new FakeRepository();
    const { processor } = await started(repository);

    await processor.changeDeletion("permanent");
    await processor.confirmPermanent();
    expect(processor.container.state).toMatchObject({
      confirmingPermanent: false,
      settings: { deletion: "permanent" },
    });

    await processor.changeDeletion("versioning");
    await processor.change({ versionNaming: "replace" });
    expect(repository.saved.map((s) => [s.deletion, s.versionNaming])).toEqual([
      ["permanent", "timestampFolder"],
      ["versioning", "timestampFolder"],
      ["versioning", "replace"],
    ]);
  });

  it("the mode already chosen is not saved again", async () => {
    const repository = new FakeRepository();
    const { processor } = await started(repository);

    await processor.changeDeletion("trash");

    expect(repository.saved).toEqual([]);
  });

  it("gives every profile the mode once confirmed, and tells the cards", async () => {
    const repository = new FakeRepository({ ...DEFAULT_SETTINGS, deletion: "versioning" });
    const { processor, profiles, notified } = await started(repository);

    processor.askApplyToAll();
    expect(processor.container.state.apply).toEqual({ type: "confirming" });
    const applying = processor.confirmApplyToAll();
    expect(processor.container.state.apply).toEqual({ type: "applying" });
    await applying;

    expect(profiles.given).toEqual(["versioning"]);
    expect(notified()).toBe(1);
    expect(processor.container.state.apply).toEqual({ type: "done" });
  });

  it("a cancelled confirmation gives nothing", async () => {
    const { processor, profiles } = await started(new FakeRepository());

    processor.askApplyToAll();
    processor.cancelApplyToAll();
    await processor.confirmApplyToAll();

    expect(profiles.given).toEqual([]);
    expect(processor.container.state.apply).toEqual({ type: "idle" });
  });

  it("nothing is given while a profile is synced", async () => {
    const activity = new MemorySyncActivity();
    const { processor, profiles } = await started(new FakeRepository(), activity);

    activity.begin("p1");
    processor.askApplyToAll();
    expect(processor.container.state).toMatchObject({ locked: true, apply: { type: "idle" } });

    activity.end("p1");
    processor.askApplyToAll();
    activity.begin("p1");
    await processor.confirmApplyToAll();
    expect(profiles.given).toEqual([]);
  });

  it("a failure is shown; a sync that started meanwhile - as such", async () => {
    const { processor, profiles, notified } = await started(new FakeRepository());

    profiles.fail = { kind: "syncBusy" };
    processor.askApplyToAll();
    await processor.confirmApplyToAll();
    expect(processor.container.state.apply).toEqual({ type: "failed", busy: true });

    profiles.fail = new Error("bridge");
    processor.askApplyToAll();
    await processor.confirmApplyToAll();
    expect(processor.container.state.apply).toEqual({ type: "failed", busy: false });
    expect(notified()).toBe(0);
  });

  it("another mode chosen hides how the last apply ended", async () => {
    const { processor } = await started(new FakeRepository());
    processor.askApplyToAll();
    await processor.confirmApplyToAll();

    await processor.changeDeletion("versioning");

    expect(processor.container.state.apply).toEqual({ type: "idle" });
  });
});

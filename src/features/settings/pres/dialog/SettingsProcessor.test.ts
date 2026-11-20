import { describe, expect, it } from "vitest";

import type { ErrorLog } from "@/core/log/ErrorLog";

import { DEFAULT_SETTINGS, type AppSettings } from "../../domain/AppSettings";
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

async function started(repository: FakeRepository) {
  const applied: AppSettings[] = [];
  const processor = new SettingsProcessor(
    repository,
    async (settings) => {
      applied.push(settings);
    },
    silentLog,
  );
  processor.container.attach();
  await processor.load();
  return { processor, applied };
}

describe("SettingsProcessor", () => {
  it("loads the settings on the appearance section", async () => {
    const saved: AppSettings = { theme: "light", language: "ru" };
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

    expect(repository.settings).toEqual({ theme: "light", language: "en" });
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
});

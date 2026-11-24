import { describe, expect, it } from "vitest";

import type { FolderPicker } from "@/core/dialog/FolderPicker";
import type { ErrorLog } from "@/core/log/ErrorLog";

import { SyncCardFailure } from "../../domain/SyncCardFailure";
import type { SyncCardRepository } from "../../domain/SyncCardRepository";
import { EMPTY_PAIR, type SyncPair } from "../../domain/SyncPair";
import { SyncCardProcessor } from "./SyncCardProcessor";

const silentLog: ErrorLog = { unexpected: () => {} };
const PROFILE = "p1";

/** The pair of one profile in memory, with the check of the core: one folder inside the other. */
class FakeRepository implements SyncCardRepository {
  saved: SyncPair[] = [];

  constructor(public pair: SyncPair = EMPTY_PAIR) {}

  get = async () => this.pair;

  update = async (_id: string, pair: SyncPair) => {
    const { source, destination } = pair;
    if (source && destination) {
      if (source === destination) throw new SyncCardFailure("samePath");
      if (source.startsWith(destination + "/") || destination.startsWith(source + "/")) {
        throw new SyncCardFailure("nestedPath");
      }
    }
    this.pair = pair;
    this.saved.push(pair);
    return pair;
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

async function started(repository: FakeRepository, picker = new FakePicker()) {
  const processor = new SyncCardProcessor(PROFILE, repository, picker, silentLog);
  processor.container.attach();
  await processor.load();
  return { processor, picker };
}

describe("SyncCardProcessor", () => {
  it("loads the pair of the profile", async () => {
    const pair: SyncPair = { ...EMPTY_PAIR, source: "/a", destination: "/b", direction: "twoWay" };
    const { processor } = await started(new FakeRepository(pair));
    expect(processor.container.state).toMatchObject({ status: "ready", pair });
  });

  it("saves the chosen folder; the dialog opens at the current one", async () => {
    const repository = new FakeRepository({ ...EMPTY_PAIR, source: "/old" });
    const { processor, picker } = await started(repository);
    picker.answer = "/data";

    await processor.pickFolder("source");

    expect(picker.from).toBe("/old");
    expect(processor.container.state).toMatchObject({
      picking: null,
      saving: false,
      pair: { source: "/data" },
    });
    expect(repository.saved).toHaveLength(1);
  });

  it("a cancelled dialog changes nothing", async () => {
    const repository = new FakeRepository();
    const { processor } = await started(repository);

    await processor.pickFolder("destination");

    expect(processor.container.state.picking).toBeNull();
    expect(repository.saved).toHaveLength(0);
  });

  it("a folder inside the other is not applied; the error is under its field", async () => {
    const repository = new FakeRepository({ ...EMPTY_PAIR, source: "/data" });
    const { processor, picker } = await started(repository);
    picker.answer = "/data/docs";

    await processor.pickFolder("destination");

    expect(processor.container.state.pair.destination).toBeNull();
    expect(processor.container.state.error).toEqual({ side: "destination", kind: "nestedPath" });
  });

  it("toggles the direction and swaps the folders", async () => {
    const repository = new FakeRepository({ ...EMPTY_PAIR, source: "/a", destination: "/b" });
    const { processor } = await started(repository);

    await processor.toggleDirection();
    await processor.swap();

    expect(processor.container.state.pair).toEqual({
      source: "/b",
      destination: "/a",
      direction: "twoWay",
      showDiff: true,
    });
  });

  it("tells when the saved pair changed, not when it stayed the same", async () => {
    const repository = new FakeRepository({ ...EMPTY_PAIR, source: "/a", destination: "/b" });
    const { processor, picker } = await started(repository);
    const effects: unknown[] = [];
    processor.container.subscribe((effect) => effects.push(effect));

    picker.answer = "/a";
    await processor.pickFolder("source");
    expect(effects).toEqual([]);

    await processor.swap();
    expect(effects).toEqual([{ type: "pairChanged" }]);
  });

  it("asks before the differences are no longer shown; a cancel keeps them", async () => {
    const repository = new FakeRepository({ ...EMPTY_PAIR, source: "/a", destination: "/b" });
    const { processor } = await started(repository);

    await processor.toggleShowDiff();
    expect(processor.container.state.confirmingNoDiff).toBe(true);
    expect(repository.saved).toHaveLength(0);

    processor.cancelNoDiff();
    expect(processor.container.state).toMatchObject({
      confirmingNoDiff: false,
      pair: { showDiff: true },
    });
    expect(repository.saved).toHaveLength(0);
  });

  it("the confirmed change is saved and is not a change of the pair", async () => {
    const repository = new FakeRepository({ ...EMPTY_PAIR, source: "/a", destination: "/b" });
    const { processor } = await started(repository);
    const effects: unknown[] = [];
    processor.container.subscribe((effect) => effects.push(effect));

    await processor.toggleShowDiff();
    await processor.confirmNoDiff();
    expect(processor.container.state).toMatchObject({
      confirmingNoDiff: false,
      pair: { showDiff: false },
    });

    // Back on - at once, no question
    await processor.toggleShowDiff();
    expect(processor.container.state.pair.showDiff).toBe(true);
    expect(repository.saved.map((pair) => pair.showDiff)).toEqual([false, true]);
    expect(effects).toEqual([]);
  });

  it("a failed load shows the retry", async () => {
    const repository = new FakeRepository();
    repository.get = async () => {
      throw new SyncCardFailure("unexpected");
    };
    const { processor } = await started(repository);
    expect(processor.container.state.status).toBe("failed");
  });
});

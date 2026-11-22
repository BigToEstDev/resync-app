import { describe, expect, it } from "vitest";

import type { ErrorLog } from "@/core/log/ErrorLog";

import { MemoryDiffViewStore } from "../../data/MemoryDiffViewStore";
import { DiffFailure } from "../../domain/DiffFailure";
import type { DiffNode, DiffReady } from "../../domain/DiffNode";
import type { DiffRepository } from "../../domain/DiffRepository";
import type { DiffViewStore } from "../../domain/DiffViewStore";
import { DiffProcessor } from "./DiffProcessor";

const PROFILE = "p1";

function node(id: number, name: string): DiffNode {
  return {
    id,
    name,
    kind: "folder",
    action: { type: "unchanged" },
    source: null,
    destination: null,
    changes: { add: 1, delete: 0, update: 0, skip: 0 },
    hasChildren: true,
  };
}

/** A build waits for `finish` / `fail`; the progress is sent by `progress`. Keeps the finished diff. */
class FakeRepository implements DiffRepository {
  kept: DiffReady | null = null;
  cancelled: string[] = [];
  childrenAsked: { nodeId: number; withUnchanged: boolean }[] = [];
  childrenFailure: DiffFailure | null = null;
  private nextRun = 1;
  private onProgress: (scanned: number) => void = () => {};
  private settle: { resolve: (ready: DiffReady) => void; reject: (e: unknown) => void } | null =
    null;

  build = (_id: string, onProgress: (scanned: number) => void) => {
    this.onProgress = onProgress;
    return new Promise<DiffReady>((resolve, reject) => {
      this.settle = { resolve, reject };
    });
  };

  current = async () => this.kept;

  children = async (_id: string, nodeId: number, withUnchanged: boolean) => {
    this.childrenAsked.push({ nodeId, withUnchanged });
    if (this.childrenFailure) throw this.childrenFailure;
    return [node(1, "a")];
  };

  cancel = async (id: string) => {
    this.cancelled.push(id);
    this.kept = null;
  };

  progress(scanned: number) {
    this.onProgress(scanned);
  }

  finish(root = node(0, "")) {
    this.kept = { root, run: this.nextRun++ };
    this.settle?.resolve(this.kept);
  }

  fail(error: unknown) {
    this.settle?.reject(error);
  }
}

class RecordingLog implements ErrorLog {
  logged: string[] = [];
  unexpected(where: string) {
    this.logged.push(where);
  }
}

/** A processor whose screen is shown and has asked for the kept diff. */
async function started(
  repository = new FakeRepository(),
  views: DiffViewStore = new MemoryDiffViewStore(),
  log = new RecordingLog(),
) {
  const processor = new DiffProcessor(PROFILE, repository, views, log);
  processor.container.attach();
  await processor.load();
  return { processor, repository, views, log };
}

async function built(processor: DiffProcessor, repository: FakeRepository) {
  const building = processor.build();
  repository.finish();
  await building;
}

describe("DiffProcessor", () => {
  it("shows the progress of a build, then the diff", async () => {
    const { processor, repository } = await started();

    const building = processor.build();
    expect(processor.container.state.status).toEqual({ type: "building", scanned: 0 });
    repository.progress(42);
    expect(processor.container.state.status).toEqual({ type: "building", scanned: 42 });
    repository.finish();
    await building;

    expect(processor.container.state.status).toMatchObject({
      type: "ready",
      root: { id: 0 },
      run: 1,
    });
  });

  it("shows why a build failed; logs only the unexpected", async () => {
    const { processor, repository, log } = await started();

    const building = processor.build();
    repository.fail(new DiffFailure("folderUnreadable", "/data"));
    await building;

    expect(processor.container.state.status).toEqual({
      type: "failed",
      kind: "folderUnreadable",
      path: "/data",
    });
    expect(log.logged).toEqual([]);

    const again = processor.build();
    repository.fail(new Error("bridge"));
    await again;
    expect(processor.container.state.status).toMatchObject({ type: "failed", kind: "unexpected" });
    expect(log.logged).toEqual(["diff.build"]);
  });

  it("ignores a build while one is on or the kept diff is asked for", async () => {
    const repository = new FakeRepository();
    const builds: unknown[] = [];
    const build = repository.build;
    repository.build = (id, onProgress) => {
      builds.push(id);
      return build(id, onProgress);
    };
    const processor = new DiffProcessor(
      PROFILE,
      repository,
      new MemoryDiffViewStore(),
      new RecordingLog(),
    );
    processor.container.attach();

    const loading = processor.load();
    void processor.build();
    await loading;
    void processor.build();
    void processor.build();

    expect(builds).toHaveLength(1);
  });

  it("a reset cancels the build and its late result is dropped", async () => {
    const { processor, repository } = await started();

    const building = processor.build();
    await processor.reset();
    repository.progress(10);
    repository.fail(new DiffFailure("cancelled"));
    await building;

    expect(repository.cancelled).toEqual([PROFILE]);
    expect(processor.container.state.status).toEqual({ type: "idle" });
  });

  it("a reset forgets the shown diff", async () => {
    const { processor, repository } = await started();
    await built(processor, repository);

    await processor.reset();

    expect(processor.container.state.status).toEqual({ type: "idle" });
    expect(repository.cancelled).toEqual([PROFILE]);
  });

  it("shows again the diff the core kept, without a scan", async () => {
    const repository = new FakeRepository();
    const views = new MemoryDiffViewStore();
    const first = await started(repository, views);
    await built(first.processor, repository);
    first.processor.stop();

    const { processor } = await started(repository, views);

    expect(processor.container.state.status).toMatchObject({ type: "ready", run: 1 });
    expect(repository.cancelled).toEqual([]);
  });

  it("leaving the tab cancels a build on", async () => {
    const { processor, repository } = await started();

    void processor.build();
    processor.stop();

    expect(repository.cancelled).toEqual([PROFILE]);
  });

  it("a failed ask for the kept diff is logged and shows none", async () => {
    const repository = new FakeRepository();
    repository.current = async () => {
      throw new Error("bridge");
    };
    const { processor, log } = await started(repository);

    expect(processor.container.state.status).toEqual({ type: "idle" });
    expect(log.logged).toEqual(["diff.load"]);
  });

  it("remembers «show all» and how the tree of a build was left", async () => {
    const repository = new FakeRepository();
    const views = new MemoryDiffViewStore();
    const first = await started(repository, views);
    await built(first.processor, repository);
    first.processor.toggleShowAll();
    first.processor.rememberExpanded(1, ["3", "7"]);
    first.processor.rememberScroll(1, 420);

    const { processor } = await started(repository, views);

    expect(processor.container.state.showAll).toBe(true);
    expect(processor.treeView(1)).toEqual({ expanded: ["3", "7"], scrollTop: 420 });
  });

  it("a new build opens its tree closed, at the top", async () => {
    const { processor, repository } = await started();
    await built(processor, repository);
    processor.rememberExpanded(1, ["3"]);
    processor.rememberScroll(1, 100);

    await built(processor, repository);

    expect(processor.treeView(2)).toEqual({ expanded: [], scrollTop: 0 });
    // A late report of the old tree changes nothing
    processor.rememberExpanded(1, ["9"]);
    expect(processor.treeView(2)).toEqual({ expanded: [], scrollTop: 0 });
  });

  it("asks for the unchanged children only when all are shown", async () => {
    const { processor, repository } = await started();

    await processor.children(0);
    processor.toggleShowAll();
    await processor.children(5);

    expect(repository.childrenAsked).toEqual([
      { nodeId: 0, withUnchanged: false },
      { nodeId: 5, withUnchanged: true },
    ]);
  });

  it("a folder of a forgotten diff is empty, without a log", async () => {
    const { processor, repository, log } = await started();
    repository.childrenFailure = new DiffFailure("diffNotReady");

    expect(await processor.children(0)).toEqual([]);
    expect(log.logged).toEqual([]);
  });
});

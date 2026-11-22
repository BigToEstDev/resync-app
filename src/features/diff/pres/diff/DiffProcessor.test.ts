import { describe, expect, it } from "vitest";

import type { ErrorLog } from "@/core/log/ErrorLog";

import { DiffFailure } from "../../domain/DiffFailure";
import type { DiffNode } from "../../domain/DiffNode";
import type { DiffRepository } from "../../domain/DiffRepository";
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

/** A build waits for `finish` / `fail`; the progress is sent by `progress`. */
class FakeRepository implements DiffRepository {
  cancelled: string[] = [];
  childrenAsked: { nodeId: number; withUnchanged: boolean }[] = [];
  childrenFailure: DiffFailure | null = null;
  private onProgress: (scanned: number) => void = () => {};
  private settle: { resolve: (root: DiffNode) => void; reject: (e: unknown) => void } | null = null;

  build = (_id: string, onProgress: (scanned: number) => void) => {
    this.onProgress = onProgress;
    return new Promise<DiffNode>((resolve, reject) => {
      this.settle = { resolve, reject };
    });
  };

  children = async (_id: string, nodeId: number, withUnchanged: boolean) => {
    this.childrenAsked.push({ nodeId, withUnchanged });
    if (this.childrenFailure) throw this.childrenFailure;
    return [node(1, "a")];
  };

  cancel = async (id: string) => {
    this.cancelled.push(id);
  };

  progress(scanned: number) {
    this.onProgress(scanned);
  }

  finish(root = node(0, "")) {
    this.settle?.resolve(root);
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

function started(repository = new FakeRepository(), log = new RecordingLog()) {
  const processor = new DiffProcessor(PROFILE, repository, log);
  processor.container.attach();
  return { processor, repository, log };
}

describe("DiffProcessor", () => {
  it("shows the progress of a build, then the diff", async () => {
    const { processor, repository } = started();

    const building = processor.build();
    expect(processor.container.state.status).toEqual({ type: "building", scanned: 0 });
    repository.progress(42);
    expect(processor.container.state.status).toEqual({ type: "building", scanned: 42 });
    repository.finish();
    await building;

    expect(processor.container.state.status).toMatchObject({ type: "ready", root: { id: 0 } });
  });

  it("shows why a build failed; logs only the unexpected", async () => {
    const { processor, repository, log } = started();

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

  it("ignores a second build while one is on", async () => {
    const { processor, repository } = started();
    const builds: unknown[] = [];
    const build = repository.build;
    repository.build = (id, onProgress) => {
      builds.push(id);
      return build(id, onProgress);
    };

    void processor.build();
    void processor.build();

    expect(builds).toHaveLength(1);
  });

  it("a reset cancels the build and its late result is dropped", async () => {
    const { processor, repository } = started();

    const building = processor.build();
    await processor.reset();
    repository.progress(10);
    repository.fail(new DiffFailure("cancelled"));
    await building;

    expect(repository.cancelled).toEqual([PROFILE]);
    expect(processor.container.state.status).toEqual({ type: "idle" });
  });

  it("a reset forgets the shown diff", async () => {
    const { processor, repository } = started();
    const building = processor.build();
    repository.finish();
    await building;

    await processor.reset();

    expect(processor.container.state.status).toEqual({ type: "idle" });
    expect(repository.cancelled).toEqual([PROFILE]);
  });

  it("asks for the unchanged children only when all are shown", async () => {
    const { processor, repository } = started();

    await processor.children(0);
    processor.toggleShowAll();
    await processor.children(5);

    expect(repository.childrenAsked).toEqual([
      { nodeId: 0, withUnchanged: false },
      { nodeId: 5, withUnchanged: true },
    ]);
  });

  it("a folder of a forgotten diff is empty, without a log", async () => {
    const { processor, repository, log } = started();
    repository.childrenFailure = new DiffFailure("diffNotReady");

    expect(await processor.children(0)).toEqual([]);
    expect(log.logged).toEqual([]);
  });
});

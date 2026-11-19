import { describe, expect, it } from "vitest";

import { ScreenContainer } from "@/core/mvi/ScreenContainer";

describe("ScreenContainer", () => {
  it("reduces the state", () => {
    const container = new ScreenContainer<{ count: number }, never>({ count: 0 });
    container.reduce((s) => ({ count: s.count + 1 }));
    expect(container.state).toEqual({ count: 1 });
  });

  it("keeps effects posted before the screen subscribes", () => {
    const container = new ScreenContainer<object, string>({});
    container.post("first");
    const received: string[] = [];
    container.subscribe((e) => received.push(e));
    container.post("second");
    expect(received).toEqual(["first", "second"]);
  });

  it("drops what a job does after the screen is left", async () => {
    const container = new ScreenContainer<{ done: boolean }, string>({ done: false });
    const received: string[] = [];
    container.subscribe((e) => received.push(e));
    container.attach();

    let finish!: () => void;
    const gate = new Promise<void>((resolve) => (finish = resolve));
    const job = container.launch(async (scope) => {
      await gate;
      scope.reduce(() => ({ done: true }));
      scope.post("done");
    });

    container.detach();
    finish();
    await job;

    expect(container.state).toEqual({ done: false });
    expect(received).toEqual([]);
  });
});

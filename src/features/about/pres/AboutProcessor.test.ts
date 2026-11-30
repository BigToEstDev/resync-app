import { describe, expect, it } from "vitest";

import type { Clipboard } from "@/core/clipboard/Clipboard";
import type { LinkOpener } from "@/core/links/LinkOpener";
import type { ErrorLog } from "@/core/log/ErrorLog";

import { addressShown, versionShown, type AppInfo } from "../domain/AppInfo";
import type { AppInfoRepository } from "../domain/AppInfoRepository";
import { AboutProcessor } from "./AboutProcessor";

const INFO: AppInfo = {
  version: "1.2.0",
  debug: false,
  repoUrl: "https://github.com/owner/app",
  siteUrl: "https://owner.github.io/app/",
  contactEmail: "dev@example.com",
};

class FakeRepository implements AppInfoRepository {
  fails = false;
  get(): Promise<AppInfo> {
    return this.fails ? Promise.reject(new Error("broken")) : Promise.resolve(INFO);
  }
}

class FakeLinks implements LinkOpener {
  readonly opened: string[] = [];
  open(url: string): Promise<void> {
    this.opened.push(url);
    return Promise.resolve();
  }
}

class FakeClipboard implements Clipboard {
  text: string | null = null;
  copy(text: string): Promise<void> {
    this.text = text;
    return Promise.resolve();
  }
}

function setUp(repository = new FakeRepository()) {
  const links = new FakeLinks();
  const clipboard = new FakeClipboard();
  const errors: string[] = [];
  const log: ErrorLog = { unexpected: (where) => errors.push(where) };
  const processor = new AboutProcessor(repository, links, clipboard, log);
  processor.container.attach();
  return { processor, links, clipboard, errors };
}

describe("AboutProcessor", () => {
  it("shows the app once its information is read", async () => {
    const { processor } = setUp();
    await processor.load();

    expect(processor.container.state).toEqual({ status: "ready", info: INFO, emailCopied: false });
  });

  it("fails to show it when it is not read", async () => {
    const repository = new FakeRepository();
    repository.fails = true;
    const { processor, errors } = setUp(repository);
    await processor.load();

    expect(processor.container.state.status).toBe("failed");
    expect(errors).toEqual(["about.load"]);
  });

  it("opens the pages of the app", async () => {
    const { processor, links } = setUp();
    await processor.load();

    await processor.openSupport();
    await processor.openPrivacyPolicy();
    await processor.openSite();
    await processor.reportIssue();
    await processor.openSourceCode();
    await processor.openLicenses();

    expect(links.opened).toEqual([
      "https://owner.github.io/app/donate",
      "https://owner.github.io/app/privacy",
      "https://owner.github.io/app/",
      "https://github.com/owner/app/issues",
      "https://github.com/owner/app",
      "https://github.com/owner/app/releases/download/v1.2.0/resync-1.2.0-THIRD_PARTY_LICENSES.txt",
    ]);
  });

  it("opens nothing before the information is read", async () => {
    const { processor, links } = setUp();

    await processor.openSite();

    expect(links.opened).toEqual([]);
  });

  it("copies the address to write to", async () => {
    const { processor, clipboard } = setUp();
    await processor.load();

    await processor.copyEmail();

    expect(clipboard.text).toBe("dev@example.com");
    expect(processor.container.state).toMatchObject({ emailCopied: true });
  });

  it("tells a debug build by its version and reads an address with no scheme", () => {
    expect(versionShown(INFO)).toBe("1.2.0");
    expect(versionShown({ ...INFO, debug: true })).toBe("1.2.0-debug");
    expect(addressShown(INFO.siteUrl)).toBe("owner.github.io/app");
  });
});

import type { Clipboard } from "@/core/clipboard/Clipboard";
import type { LinkOpener } from "@/core/links/LinkOpener";
import type { ErrorLog } from "@/core/log/ErrorLog";
import { ScreenContainer, type NoEffect, type Processor } from "@/core/mvi/ScreenContainer";

import { appLinks, type AppInfo, type AppLinks } from "../domain/AppInfo";
import type { AppInfoRepository } from "../domain/AppInfoRepository";
import { initialAboutState, type AboutState } from "./AboutState";

/**
 * "About" in the settings: the app and its build, free under GPL-3.0 with the support of the project, the
 * privacy, where to write, the source code. The pages open in the browser, the address is copied.
 */
export class AboutProcessor implements Processor<AboutState, NoEffect> {
  readonly container = new ScreenContainer<AboutState, NoEffect>(initialAboutState);

  constructor(
    private readonly repository: AppInfoRepository,
    private readonly links: LinkOpener,
    private readonly clipboard: Clipboard,
    private readonly errorLog: ErrorLog,
  ) {}

  start(): void {
    void this.load();
  }

  load(): Promise<void> {
    this.container.reduce(() => ({ status: "loading" }));
    return this.container.launch(async (scope) => {
      try {
        const info = await this.repository.get();
        scope.reduce(() => ({ status: "ready", info, emailCopied: false }));
      } catch (error) {
        this.errorLog.unexpected("about.load", error);
        scope.reduce(() => ({ status: "failed" }));
      }
    });
  }

  openSupport(): Promise<void> {
    return this.openLink((links) => links.support);
  }

  openPrivacyPolicy(): Promise<void> {
    return this.openLink((links) => links.privacyPolicy);
  }

  openSite(): Promise<void> {
    return this.openLink((_, info) => info.siteUrl);
  }

  reportIssue(): Promise<void> {
    return this.openLink((links) => links.issues);
  }

  openSourceCode(): Promise<void> {
    return this.openLink((_, info) => info.repoUrl);
  }

  openLicenses(): Promise<void> {
    return this.openLink((links) => links.licenses);
  }

  copyEmail(): Promise<void> {
    const info = this.info();
    if (info === null) return Promise.resolve();
    return this.container.launch(async (scope) => {
      try {
        await this.clipboard.copy(info.contactEmail);
        scope.reduce((s) => (s.status === "ready" ? { ...s, emailCopied: true } : s));
      } catch (error) {
        this.errorLog.unexpected("about.copyEmail", error);
      }
    });
  }

  private info(): AppInfo | null {
    const state = this.container.state;
    return state.status === "ready" ? state.info : null;
  }

  private async openLink(pick: (links: AppLinks, info: AppInfo) => string): Promise<void> {
    const info = this.info();
    if (info === null) return;
    try {
      await this.links.open(pick(appLinks(info), info));
    } catch (error) {
      this.errorLog.unexpected("about.openLink", error);
    }
  }
}

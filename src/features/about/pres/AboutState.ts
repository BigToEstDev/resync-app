import type { AppInfo } from "../domain/AppInfo";

export type AboutState =
  | { status: "loading" }
  | { status: "failed" }
  | {
      status: "ready";
      info: AppInfo;
      /** The address to write to is in the clipboard. */
      emailCopied: boolean;
    };

export const initialAboutState: AboutState = { status: "loading" };

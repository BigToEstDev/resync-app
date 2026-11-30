import { openUrl } from "@tauri-apps/plugin-opener";

import type { LinkOpener } from "./LinkOpener";

/**
 * The browser through the `opener` plugin. Only the app's own pages - its repository and its site - may be
 * opened: `opener:allow-open-url` in `src-tauri/capabilities/default.json`.
 */
export class TauriLinkOpener implements LinkOpener {
  open(url: string): Promise<void> {
    return openUrl(url);
  }
}

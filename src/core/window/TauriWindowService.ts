import { getCurrentWindow } from "@tauri-apps/api/window";

import type { WindowPlatform, WindowService } from "./WindowService";

// WebView2 says "Windows", WKWebView "Macintosh"; everything else is WebKitGTK on Linux
function detectPlatform(userAgent: string): WindowPlatform {
  if (userAgent.includes("Macintosh")) return "macos";
  if (userAgent.includes("Windows")) return "windows";
  return "linux";
}

/** The window through the Tauri API; the rights it needs are in `src-tauri/capabilities/default.json`. */
export class TauriWindowService implements WindowService {
  readonly platform = detectPlatform(navigator.userAgent);
  private readonly window = getCurrentWindow();

  minimize(): Promise<void> {
    return this.window.minimize();
  }

  toggleMaximize(): Promise<void> {
    return this.window.toggleMaximize();
  }

  close(): Promise<void> {
    return this.window.close();
  }

  isMaximized(): Promise<boolean> {
    return this.window.isMaximized();
  }

  onResized(listener: () => void): Promise<() => void> {
    return this.window.onResized(() => listener());
  }
}

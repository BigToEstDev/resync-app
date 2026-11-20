import { open } from "@tauri-apps/plugin-dialog";

import type { FolderPicker } from "./FolderPicker";

/** The folder dialog of the OS through the `dialog` plugin (`dialog:allow-open` in the capability). */
export class TauriFolderPicker implements FolderPicker {
  async pick(from: string | null): Promise<string | null> {
    const chosen = await open({ directory: true, multiple: false, defaultPath: from ?? undefined });
    return chosen ?? null;
  }
}

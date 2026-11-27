import { open } from "@tauri-apps/plugin-dialog";

import type { FilePicker } from "./FilePicker";

/** The file dialog of the OS through the `dialog` plugin (`dialog:allow-open` in the capability). */
export class TauriFilePicker implements FilePicker {
  async pick(from: string | null): Promise<string | null> {
    const chosen = await open({
      directory: false,
      multiple: false,
      defaultPath: from ?? undefined,
    });
    return chosen ?? null;
  }
}

import { invoke } from "@tauri-apps/api/core";

import type { AppInfo } from "../domain/AppInfo";
import type { AppInfoRepository } from "../domain/AppInfoRepository";

/** The build and the addresses of the app, through `app_info`. */
export class TauriAppInfoRepository implements AppInfoRepository {
  get(): Promise<AppInfo> {
    return invoke<AppInfo>("app_info");
  }
}

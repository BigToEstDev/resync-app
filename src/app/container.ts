import type { FolderPicker } from "@/core/dialog/FolderPicker";
import { TauriFolderPicker } from "@/core/dialog/TauriFolderPicker";
import { ConsoleErrorLog, type ErrorLog } from "@/core/log/ErrorLog";
import { TauriWindowService } from "@/core/window/TauriWindowService";
import type { WindowService } from "@/core/window/WindowService";
import { TauriDiffRepository } from "@/features/diff/data/TauriDiffRepository";
import { MemoryDiffViewStore } from "@/features/diff/data/MemoryDiffViewStore";
import type { DiffRepository } from "@/features/diff/domain/DiffRepository";
import type { DiffViewStore } from "@/features/diff/domain/DiffViewStore";
import { TauriProfileRepository } from "@/features/profiles/data/TauriProfileRepository";
import type { ProfileRepository } from "@/features/profiles/domain/ProfileRepository";
import { TauriSettingsRepository } from "@/features/settings/data/TauriSettingsRepository";
import type { SettingsRepository } from "@/features/settings/domain/SettingsRepository";
import { TauriSyncCardRepository } from "@/features/sync-card/data/TauriSyncCardRepository";
import type { SyncCardRepository } from "@/features/sync-card/domain/SyncCardRepository";

/**
 * Everything screens and routes depend on, built once in one place - the composition root. Screens get
 * it through React context (`useAppContainer`), route guards through the router context.
 *
 * A feature adds its repositories here as it gets them. Tests build their own processors with fakes.
 */
export interface AppContainer {
  errorLog: ErrorLog;
  window: WindowService;
  folderPicker: FolderPicker;
  profiles: ProfileRepository;
  syncCard: SyncCardRepository;
  settings: SettingsRepository;
  diff: DiffRepository;
  diffViews: DiffViewStore;
}

export function createAppContainer(): AppContainer {
  return {
    errorLog: new ConsoleErrorLog(),
    window: new TauriWindowService(),
    folderPicker: new TauriFolderPicker(),
    profiles: new TauriProfileRepository(),
    syncCard: new TauriSyncCardRepository(),
    settings: new TauriSettingsRepository(),
    diff: new TauriDiffRepository(),
    diffViews: new MemoryDiffViewStore(),
  };
}

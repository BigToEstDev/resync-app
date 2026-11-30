import { NavigatorClipboard, type Clipboard } from "@/core/clipboard/Clipboard";
import { MemorySyncActivity, type SyncActivity } from "@/core/activity/SyncActivity";
import { MemoryChanges, type Changes } from "@/core/changes/Changes";
import type { FilePicker } from "@/core/dialog/FilePicker";
import type { FolderPicker } from "@/core/dialog/FolderPicker";
import { TauriFilePicker } from "@/core/dialog/TauriFilePicker";
import { TauriFolderPicker } from "@/core/dialog/TauriFolderPicker";
import type { LinkOpener } from "@/core/links/LinkOpener";
import { TauriLinkOpener } from "@/core/links/TauriLinkOpener";
import { ConsoleErrorLog, type ErrorLog } from "@/core/log/ErrorLog";
import { TauriWindowService } from "@/core/window/TauriWindowService";
import type { WindowService } from "@/core/window/WindowService";
import { TauriAppInfoRepository } from "@/features/about/data/TauriAppInfoRepository";
import type { AppInfoRepository } from "@/features/about/domain/AppInfoRepository";
import { TauriGlobalFilter } from "@/features/filter/data/TauriGlobalFilter";
import { TauriProfileFilter } from "@/features/filter/data/TauriProfileFilter";
import type { FilterList } from "@/features/filter/domain/FilterList";
import { TauriDiffRepository } from "@/features/diff/data/TauriDiffRepository";
import { MemoryDiffViewStore } from "@/features/diff/data/MemoryDiffViewStore";
import { TauriSyncRepository } from "@/features/diff/data/TauriSyncRepository";
import type { DiffRepository } from "@/features/diff/domain/DiffRepository";
import type { DiffViewStore } from "@/features/diff/domain/DiffViewStore";
import type { SyncRepository } from "@/features/diff/domain/SyncRepository";
import { TauriPresetRepository } from "@/features/profiles/data/TauriPresetRepository";
import { TauriProfileRepository } from "@/features/profiles/data/TauriProfileRepository";
import { MemoryPresetChanges, type PresetChanges } from "@/features/profiles/domain/PresetChanges";
import type { PresetRepository } from "@/features/profiles/domain/PresetRepository";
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
  filePicker: FilePicker;
  /** The browser of the system - the app's own pages only. */
  links: LinkOpener;
  clipboard: Clipboard;
  presets: PresetRepository;
  presetChanges: PresetChanges;
  profiles: ProfileRepository;
  /** The profiles changed elsewhere - the settings gave all of them a mode: the cards read anew. */
  profileChanges: Changes;
  syncCard: SyncCardRepository;
  settings: SettingsRepository;
  /** What is not synced in any profile. */
  globalFilter: FilterList;
  /** What of a profile's pair is not synced. */
  profileFilter: (profileId: string) => FilterList;
  /** The global filter changed: what is scanned is another for every profile - the cards read anew. */
  filterChanges: Changes;
  diff: DiffRepository;
  diffViews: DiffViewStore;
  sync: SyncRepository;
  syncActivity: SyncActivity;
  /** The build and the addresses of the app - "About". */
  appInfo: AppInfoRepository;
}

export function createAppContainer(): AppContainer {
  return {
    errorLog: new ConsoleErrorLog(),
    window: new TauriWindowService(),
    folderPicker: new TauriFolderPicker(),
    filePicker: new TauriFilePicker(),
    links: new TauriLinkOpener(),
    clipboard: new NavigatorClipboard(),
    presets: new TauriPresetRepository(),
    presetChanges: new MemoryPresetChanges(),
    profiles: new TauriProfileRepository(),
    profileChanges: new MemoryChanges(),
    syncCard: new TauriSyncCardRepository(),
    settings: new TauriSettingsRepository(),
    globalFilter: new TauriGlobalFilter(),
    profileFilter: (profileId) => new TauriProfileFilter(profileId),
    filterChanges: new MemoryChanges(),
    diff: new TauriDiffRepository(),
    diffViews: new MemoryDiffViewStore(),
    sync: new TauriSyncRepository(),
    syncActivity: new MemorySyncActivity(),
    appInfo: new TauriAppInfoRepository(),
  };
}

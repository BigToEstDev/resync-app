import { MemoryChanges, type Changes } from "@/core/changes/Changes";

/**
 * Tells the screens showing the presets that the presets were changed somewhere else - renamed, deleted
 * or created in the settings - so they read them anew. In memory.
 */
export type PresetChanges = Changes;

export { MemoryChanges as MemoryPresetChanges };

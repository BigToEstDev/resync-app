/**
 * Tells the screens showing the presets that the presets were changed somewhere else - renamed, deleted
 * or created in the settings - so they read them anew. In memory.
 */
export interface PresetChanges {
  notify(): void;
  /** Calls `listener` on every change; returns the unsubscribe. */
  subscribe(listener: () => void): () => void;
}

export class MemoryPresetChanges implements PresetChanges {
  private readonly listeners = new Set<() => void>();

  notify(): void {
    this.listeners.forEach((listener) => listener());
  }

  subscribe(listener: () => void): () => void {
    this.listeners.add(listener);
    return () => {
      this.listeners.delete(listener);
    };
  }
}

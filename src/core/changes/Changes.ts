/**
 * Tells the screens showing some data that it was changed somewhere else - so they read it anew. In
 * memory.
 */
export interface Changes {
  notify(): void;
  /** Calls `listener` on every change; returns the unsubscribe. */
  subscribe(listener: () => void): () => void;
}

export class MemoryChanges implements Changes {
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

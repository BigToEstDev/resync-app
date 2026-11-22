/**
 * Which profile is being synced, for the screens that must wait for it: while one is, the tabs do not
 * switch, and no profile is created or deleted. In memory, like the sync itself.
 */
export interface SyncActivity {
  /** The profile being synced; `null` - none. */
  readonly profileId: string | null;
  begin(profileId: string): void;
  /** Ends the sync of `profileId`; another profile's is left as it is. */
  end(profileId: string): void;
  /** Calls `listener` on every change; returns the unsubscribe. */
  subscribe(listener: (profileId: string | null) => void): () => void;
}

export class MemorySyncActivity implements SyncActivity {
  private current: string | null = null;
  private readonly listeners = new Set<(profileId: string | null) => void>();

  get profileId(): string | null {
    return this.current;
  }

  begin(profileId: string): void {
    this.change(profileId);
  }

  end(profileId: string): void {
    if (this.current === profileId) this.change(null);
  }

  subscribe(listener: (profileId: string | null) => void): () => void {
    this.listeners.add(listener);
    return () => {
      this.listeners.delete(listener);
    };
  }

  private change(profileId: string | null): void {
    this.current = profileId;
    this.listeners.forEach((listener) => listener(profileId));
  }
}

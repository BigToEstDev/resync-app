import { createStore, type StoreApi } from "zustand/vanilla";

/**
 * The state and the one-shot effects of one screen.
 *
 * A processor owns one and exposes intents as its own methods; there is no base class. Inside an intent:
 * `reduce` for a new state, `post` for an effect the screen reacts to once (a dialog, a navigation),
 * `launch` for async work.
 *
 * Async work is bound to the screen being shown: once the screen is left (`detach`), a launched job may
 * still finish, but its `reduce` and `post` are dropped. React's StrictMode attaches, detaches and attaches
 * again in development; a job started after the second attach belongs to it and is kept.
 */
export class ScreenContainer<S, E> {
  readonly store: StoreApi<S>;

  private readonly listeners = new Set<(effect: E) => void>();
  // Effects posted while nothing listens wait for the screen
  private readonly pending: E[] = [];
  private generation = 0;
  private attached = false;

  constructor(initial: S) {
    this.store = createStore<S>()(() => initial);
  }

  get state(): S {
    return this.store.getState();
  }

  reduce(update: (state: S) => S): void {
    this.store.setState(update(this.store.getState()), true);
  }

  post(effect: E): void {
    if (this.listeners.size === 0) {
      this.pending.push(effect);
      return;
    }
    this.listeners.forEach((listener) => listener(effect));
  }

  /**
   * Runs async work of an intent. `scope` is valid only while the screen that started the job is shown;
   * changes made through it afterwards are dropped.
   */
  launch(job: (scope: LaunchScope<S, E>) => Promise<void>): Promise<void> {
    const generation = this.generation;
    const isActive = () => this.attached && this.generation === generation;
    const scope: LaunchScope<S, E> = {
      isActive,
      reduce: (update) => {
        if (isActive()) this.reduce(update);
      },
      post: (effect) => {
        if (isActive()) this.post(effect);
      },
    };
    return job(scope);
  }

  /** Delivers effects to the screen; returns the unsubscribe. */
  subscribe(listener: (effect: E) => void): () => void {
    this.listeners.add(listener);
    this.pending.splice(0).forEach(listener);
    return () => {
      this.listeners.delete(listener);
    };
  }

  attach(): void {
    this.generation += 1;
    this.attached = true;
  }

  detach(): void {
    this.generation += 1;
    this.attached = false;
  }
}

export interface LaunchScope<S, E> {
  isActive(): boolean;
  reduce(update: (state: S) => S): void;
  post(effect: E): void;
}

/** The effect type of a screen that posts none. Not `never`: a container of `never` cannot be passed around. */
export type NoEffect = undefined;

/** What `useProcessor` needs of a processor: its container, and what to do when the screen opens. */
export interface Processor<S, E> {
  readonly container: ScreenContainer<S, E>;
  /** The intent that runs when the screen is shown. */
  start?(): void;
  /** The intent that runs when the screen is left: stop what is no use without it. */
  stop?(): void;
}

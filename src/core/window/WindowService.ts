/** The OS the app runs on, as far as the window cares: macOS keeps its own window buttons. */
export type WindowPlatform = "macos" | "windows" | "linux";

/**
 * The app's own window: what the custom title bar does with it. An interface so that the UI does not call
 * Tauri directly and stays testable.
 */
export interface WindowService {
  readonly platform: WindowPlatform;
  minimize(): Promise<void>;
  toggleMaximize(): Promise<void>;
  close(): Promise<void>;
  isMaximized(): Promise<boolean>;
  /** Calls `listener` on every resize of the window; resolves to the unsubscribe. */
  onResized(listener: () => void): Promise<() => void>;
}

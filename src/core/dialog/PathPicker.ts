/** A system dialog to choose one path. An interface so that the UI does not call Tauri directly. */
export interface PathPicker {
  /** The chosen path, or `null` when the dialog was cancelled. `from` - where the dialog opens. */
  pick(from: string | null): Promise<string | null>;
}

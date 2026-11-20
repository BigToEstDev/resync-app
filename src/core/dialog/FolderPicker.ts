/** The system dialog to choose a folder. An interface so that the UI does not call Tauri directly. */
export interface FolderPicker {
  /** The chosen folder, or `null` when the dialog was cancelled. `from` - where the dialog opens. */
  pick(from: string | null): Promise<string | null>;
}

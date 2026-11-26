/** A filter as its screen shows it. */
export interface FilterFolders {
  /** The folders of this filter, in the order they were added. */
  folders: string[];
  /** The folders of another filter that act here too - shown, not changed here. */
  inherited: string[];
  /** Where the folder dialog opens; `null` - where the system opens it. */
  pickFrom: string | null;
}

/**
 * One filter of folders not synced: the global one or a profile's. Every method fails with a
 * `FilterFailure`; a change returns the folders as saved.
 */
export interface FilterList {
  load(): Promise<FilterFolders>;
  add(folder: string): Promise<string[]>;
  remove(folder: string): Promise<string[]>;
}

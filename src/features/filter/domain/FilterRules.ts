/**
 * What one filter holds. In the global filter the folders and the files are absolute paths, in the filter
 * of a profile - paths from the root of its pair; a mask is matched with the name of a file, wherever it is.
 */
export interface FilterRules {
  folders: string[];
  files: string[];
  masks: string[];
}

export const EMPTY_RULES: FilterRules = { folders: [], files: [], masks: [] };

/** The same rules, in the same order. */
export function sameRules(a: FilterRules, b: FilterRules): boolean {
  return sameList(a.folders, b.folders) && sameList(a.files, b.files) && sameList(a.masks, b.masks);
}

function sameList(a: string[], b: string[]): boolean {
  return a.length === b.length && a.every((value, i) => value === b[i]);
}

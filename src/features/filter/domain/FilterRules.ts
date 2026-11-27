/** The kind of a rule of a filter - the list it is in. */
export type RuleKind = "folder" | "file" | "mask";

export const RULE_KINDS: readonly RuleKind[] = ["folder", "file", "mask"];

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

/** The list of the rules of `kind`. */
export function rulesOf(rules: FilterRules, kind: RuleKind): string[] {
  switch (kind) {
    case "folder":
      return rules.folders;
    case "file":
      return rules.files;
    case "mask":
      return rules.masks;
  }
}

/** How many rules there are, of every kind. */
export function rulesCount(rules: FilterRules): number {
  return rules.folders.length + rules.files.length + rules.masks.length;
}

/** The same rules, in the same order. */
export function sameRules(a: FilterRules, b: FilterRules): boolean {
  return RULE_KINDS.every((kind) => sameList(rulesOf(a, kind), rulesOf(b, kind)));
}

function sameList(a: string[], b: string[]): boolean {
  return a.length === b.length && a.every((value, i) => value === b[i]);
}

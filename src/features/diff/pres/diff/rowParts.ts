import { CheckedState } from "@headless-tree/core";
import type { useTranslation } from "react-i18next";

import type { CheckState, DiffAction, DiffNode } from "../../domain/DiffNode";

/** What a row reads its texts with. */
export type Translate = ReturnType<typeof useTranslation<"diff">>["t"];

/** The checkbox of the tree as the core names it; `null` - none. */
export function checkOf(node: DiffNode, checked: CheckedState): CheckState | null {
  if (node.check === null) return null;
  if (checked === CheckedState.Checked) return "excluded";
  return checked === CheckedState.Indeterminate ? "partial" : "included";
}

/**
 * Whether the node has the item «add to filter» and it is active: none for a node already in a filter or
 * still loading; not active for a link or an unreadable one, or unless `editable`.
 */
export function filterMenu(node: DiffNode, editable: boolean): "none" | "disabled" | "active" {
  const { action } = node;
  // A loading row has no node yet
  if (node.id < 0 || (action.type === "skip" && action.reason === "filtered")) return "none";
  if (node.kind === "link" || action.type === "skip" || !editable) return "disabled";
  return "active";
}

/**
 * The tooltip of a node whatever the way: left out, a folder kept, unchanged, skipped; `null` - the one of
 * its action, by the way of the tree.
 */
export function commonLabel(
  t: Translate,
  action: DiffAction,
  check: CheckState | null,
): string | null {
  if (check === "excluded") return t("status_excluded");
  if (check === "partial" && action.type === "delete") return t("status_delete_partial");
  switch (action.type) {
    case "unchanged":
      return t("status_unchanged");
    case "skip":
      return skipLabel(t, action);
    default:
      return null;
  }
}

function skipLabel(t: Translate, action: Extract<DiffAction, { type: "skip" }>): string {
  switch (action.reason) {
    case "link":
      return t("skip_link");
    case "unreadable":
      return t("skip_unreadable", { message: action.message });
    case "filtered":
      return t("skip_filtered");
  }
}

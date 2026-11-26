import {
  Ban,
  Link2,
  Minus,
  Pencil,
  Plus,
  TriangleExclamationPoint,
  type LucideIcon,
} from "lucide-react";

import type { ActionType, CheckState, DiffAction } from "../../domain/DiffNode";

/** How an action looks in the tree: the icon of the status column, its color, the tint of the row. */
export interface ActionLook {
  icon: LucideIcon | null;
  /** The color of the icon (and of the count of the action). */
  text: string;
  /** The background of the whole row; none for a node left as it is. */
  row: string;
  /** The color of the name; none - as the text is. */
  name: string;
}

const SKIP_ICONS = {
  link: Link2,
  unreadable: TriangleExclamationPoint,
} as const satisfies Record<
  Exclude<Extract<DiffAction, { type: "skip" }>["reason"], "filtered">,
  LucideIcon
>;

const LOOKS: Record<Exclude<ActionType, "skip">, ActionLook> = {
  add: { icon: Plus, text: "text-diff-added", row: "bg-diff-added/15", name: "" },
  delete: { icon: Minus, text: "text-diff-deleted", row: "bg-diff-deleted/15", name: "" },
  update: { icon: Pencil, text: "text-diff-modified", row: "bg-diff-modified/15", name: "" },
  unchanged: { icon: null, text: "", row: "", name: "" },
};

/** Left out by the user - in a filter or unchecked: grey, the whole row, no tint. */
const LEFT_OUT: ActionLook = {
  icon: Ban,
  text: "text-muted-foreground",
  row: "",
  name: "text-muted-foreground",
};

/** A folder to delete with something excluded inside: it stays - only what is included goes. */
const KEPT: ActionLook = { icon: null, text: "", row: "", name: "" };

/**
 * The look of a node by its action and its checkbox: excluded - left out, whatever its action; partly
 * excluded and to delete - kept.
 */
export function actionLook(action: DiffAction, check: CheckState | null = null): ActionLook {
  if (check === "excluded") return LEFT_OUT;
  if (check === "partial" && action.type === "delete") return KEPT;
  if (action.type !== "skip") return LOOKS[action.type];
  if (action.reason === "filtered") return LEFT_OUT;
  return { icon: SKIP_ICONS[action.reason], text: "text-muted-foreground", row: "", name: "" };
}

/** The look of a count of `ChangeCounts`, the same as of its action. */
export const COUNT_LOOKS = {
  add: { sign: "+", text: LOOKS.add.text },
  delete: { sign: "−", text: LOOKS.delete.text },
  update: { sign: "~", text: LOOKS.update.text },
  skip: { sign: "!", text: "text-muted-foreground" },
} as const;

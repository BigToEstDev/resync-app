import {
  Link2,
  Minus,
  Pencil,
  Plus,
  TriangleExclamationPoint,
  type LucideIcon,
} from "lucide-react";

import type { ActionType, DiffAction } from "../../domain/DiffNode";

/** How an action looks in the tree: the icon of the status column, its color, the tint of the row. */
export interface ActionLook {
  icon: LucideIcon | null;
  /** The color of the icon (and of the count of the action). */
  text: string;
  /** The background of the whole row; none for a node left as it is. */
  row: string;
}

const LOOKS: Record<Exclude<ActionType, "skip">, ActionLook> = {
  add: { icon: Plus, text: "text-diff-added", row: "bg-diff-added/15" },
  delete: { icon: Minus, text: "text-diff-deleted", row: "bg-diff-deleted/15" },
  update: { icon: Pencil, text: "text-diff-modified", row: "bg-diff-modified/15" },
  unchanged: { icon: null, text: "", row: "" },
};

export function actionLook(action: DiffAction): ActionLook {
  if (action.type !== "skip") return LOOKS[action.type];
  return {
    icon: action.reason === "link" ? Link2 : TriangleExclamationPoint,
    text: "text-muted-foreground",
    row: "",
  };
}

/** The look of a count of `ChangeCounts`, the same as of its action. */
export const COUNT_LOOKS = {
  add: { sign: "+", text: LOOKS.add.text },
  delete: { sign: "−", text: LOOKS.delete.text },
  update: { sign: "~", text: LOOKS.update.text },
  skip: { sign: "!", text: "text-muted-foreground" },
} as const;

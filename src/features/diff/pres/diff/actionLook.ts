import {
  ArrowLeft,
  ArrowRight,
  Ban,
  GitCompareArrows,
  Link2,
  Minus,
  Pencil,
  Plus,
  TriangleExclamationPoint,
  type LucideIcon,
} from "lucide-react";

import type { ChangeCounts, CheckState, DiffAction, Side } from "../../domain/DiffNode";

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

type ChangedAction = Extract<DiffAction, { side: Side }>;

/** The colors of what the sync does, whichever way. */
const COLORS: Record<ChangedAction["type"] | "conflict", Pick<ActionLook, "text" | "row">> = {
  add: { text: "text-diff-added", row: "bg-diff-added/15" },
  delete: { text: "text-diff-deleted", row: "bg-diff-deleted/15" },
  update: { text: "text-diff-modified", row: "bg-diff-modified/15" },
  conflict: { text: "text-diff-conflict", row: "bg-diff-conflict/15" },
};

/** One way the icon is the kind of the action - the side is always the destination. */
const ONE_WAY_ICONS: Record<ChangedAction["type"], LucideIcon> = {
  add: Plus,
  delete: Minus,
  update: Pencil,
};

/** Two ways the icon is the side the action is done on; its color is the kind. */
const SIDE_ICONS: Record<Side, LucideIcon> = { source: ArrowLeft, destination: ArrowRight };

const SKIP_ICONS = {
  link: Link2,
  unreadable: TriangleExclamationPoint,
} as const satisfies Record<
  Exclude<Extract<DiffAction, { type: "skip" }>["reason"], "filtered">,
  LucideIcon
>;

const NONE: ActionLook = { icon: null, text: "", row: "", name: "" };

/** Left out by the user - in a filter or unchecked: grey, the whole row, no tint. */
const LEFT_OUT: ActionLook = {
  icon: Ban,
  text: "text-muted-foreground",
  row: "",
  name: "text-muted-foreground",
};

/** A folder to delete with something excluded inside: it stays - only what is included goes. */
const KEPT = NONE;

/**
 * The look of a node by its action and its checkbox: excluded - left out, whatever its action; partly
 * excluded and to delete - kept. `icon` - of a changed one, by the mode of the tree.
 */
function lookOf(
  action: DiffAction,
  check: CheckState | null,
  icon: (action: ChangedAction) => LucideIcon,
): ActionLook {
  if (check === "excluded") return LEFT_OUT;
  if (check === "partial" && action.type === "delete") return KEPT;
  switch (action.type) {
    case "add":
    case "delete":
    case "update":
      return { icon: icon(action), ...COLORS[action.type], name: "" };
    case "conflict":
      return { icon: GitCompareArrows, ...COLORS.conflict, name: "" };
    case "unchanged":
      return NONE;
    case "skip":
      if (action.reason === "filtered") return LEFT_OUT;
      return { icon: SKIP_ICONS[action.reason], text: "text-muted-foreground", row: "", name: "" };
  }
}

/** One way: the kind of the action - added, deleted, replaced. */
export function oneWayLook(action: DiffAction, check: CheckState | null = null): ActionLook {
  return lookOf(action, check, (changed) => ONE_WAY_ICONS[changed.type]);
}

/** Two ways: the side the action is done on - → the destination, ← the source - in the color of its kind. */
export function twoWayLook(action: DiffAction, check: CheckState | null = null): ActionLook {
  return lookOf(action, check, (changed) => SIDE_ICONS[changed.side]);
}

/** The look of a count of `ChangeCounts`: its sign and color. */
export interface CountLook {
  key: keyof ChangeCounts;
  sign: string;
  text: string;
}

const SKIPPED: CountLook = { key: "skip", sign: "!", text: "text-muted-foreground" };

/** One way - by the kind of the action, as its icon. */
export const ONE_WAY_COUNTS: readonly CountLook[] = [
  { key: "add", sign: "+", text: COLORS.add.text },
  { key: "delete", sign: "−", text: COLORS.delete.text },
  { key: "update", sign: "~", text: COLORS.update.text },
  SKIPPED,
];

/** Two ways - by the side, as the arrows of the tree; the conflicts not chosen yet. */
export const TWO_WAY_COUNTS: readonly CountLook[] = [
  { key: "toDestination", sign: "→", text: "" },
  { key: "toSource", sign: "←", text: "" },
  { key: "conflict", sign: "≠", text: COLORS.conflict.text },
  SKIPPED,
];

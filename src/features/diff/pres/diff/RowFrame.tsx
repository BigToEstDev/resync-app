import { CheckedState, type ItemInstance } from "@headless-tree/core";
import {
  ChevronRight,
  File,
  Folder,
  FolderOpen,
  Link2,
  ListFilterPlus,
  LoaderCircle,
} from "lucide-react";
import type { CSSProperties, ReactNode } from "react";
import { useTranslation } from "react-i18next";

import { Checkbox } from "@/components/ui/checkbox";
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuTrigger,
} from "@/components/ui/context-menu";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { cn } from "@/lib/utils";

import type {
  ChangeCounts,
  CheckState,
  DiffAction,
  DiffDirection,
  DiffNode,
} from "../../domain/DiffNode";
import type { ActionLook } from "./actionLook";
import { ChangeCountsView } from "./ChangeCountsView";

/** What every row of the tree gets, whichever way the diff goes. */
export interface RowProps {
  item: ItemInstance<DiffNode>;
  style: CSSProperties;
  /** The checkbox can be clicked now. */
  checkable: boolean;
  /** What below the node is synced. */
  included: ChangeCounts;
  /** A menu of the node can be chosen now: nothing else is on its way. */
  editable: boolean;
  /** The node is being added to the filter. */
  adding: boolean;
  onAddToFilter: () => void;
}

export type Translate = ReturnType<typeof useTranslation<"diff">>["t"];

/** The checkbox of the tree as the core names it; `null` - none. */
export function checkOf(node: DiffNode, checked: CheckedState): CheckState | null {
  if (node.check === null) return null;
  if (checked === CheckedState.Checked) return "excluded";
  return checked === CheckedState.Indeterminate ? "partial" : "included";
}

/** The indent of one level of the tree, in pixels. */
const INDENT_PX = 16;

/**
 * The frame of a row: the status column - the checkbox «exclude» and the action (`look`, `label` in the
 * tooltip, `marked` - a dot over it), the name with its level, the counts of a folder. The whole row is
 * tinted by the action while it is synced; an excluded one is not. A right click - `menu`, none when
 * `null`. `busy` - something of the node is on its way.
 */
export function RowFrame({
  item,
  style,
  checkable,
  included,
  direction,
  look,
  label,
  marked = false,
  busy,
  menu,
}: {
  item: ItemInstance<DiffNode>;
  style: CSSProperties;
  checkable: boolean;
  included: ChangeCounts;
  direction: DiffDirection;
  look: ActionLook;
  label: string;
  marked?: boolean;
  busy: boolean;
  menu: ReactNode | null;
}) {
  const node = item.getItemData();
  const checked = item.getCheckedState();
  const folder = node.kind === "folder";
  // A clear checkbox - the node is synced
  const tinted = look.row && checked === CheckedState.Unchecked;

  const row = (
    <div
      {...item.getProps()}
      style={style}
      className={cn(
        "flex cursor-default items-center gap-2 rounded-md pr-2 text-sm outline-none select-none",
        tinted ? look.row : "hover:bg-muted",
        item.isFocused() && "ring-1 ring-ring/50 ring-inset",
      )}
    >
      <CheckCell item={item} checked={checked} disabled={!checkable} />
      <StatusCell look={look} label={label} marked={marked} />
      <span
        className="flex min-w-0 flex-1 items-center gap-1.5"
        style={{ paddingLeft: item.getItemMeta().level * INDENT_PX }}
      >
        <ChevronRight
          className={cn(
            "size-3.5 shrink-0 text-muted-foreground transition-transform",
            item.isExpanded() && "rotate-90",
            !(folder && node.hasChildren) && "invisible",
          )}
        />
        <KindIcon node={node} expanded={item.isExpanded()} />
        <span className={cn("truncate", look.name)}>{node.name}</span>
        {(item.isLoading() || busy) && (
          <LoaderCircle className="size-3.5 shrink-0 animate-spin text-muted-foreground" />
        )}
      </span>
      {folder && checkOf(node, checked) !== "excluded" && (
        <ChangeCountsView counts={included} direction={direction} />
      )}
    </div>
  );
  if (menu === null) return row;
  return (
    <ContextMenu>
      <ContextMenuTrigger asChild>{row}</ContextMenuTrigger>
      <ContextMenuContent>{menu}</ContextMenuContent>
    </ContextMenu>
  );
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

export function FilterMenuItem({ disabled, onAdd }: { disabled: boolean; onAdd: () => void }) {
  const { t } = useTranslation("diff");

  return (
    <ContextMenuItem disabled={disabled} onSelect={onAdd}>
      <ListFilterPlus />
      {t("add_to_filter")}
    </ContextMenuItem>
  );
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

/** Whether the node is synced: none for a node with nothing to sync. The row does not get the click. */
function CheckCell({
  item,
  checked,
  disabled,
}: {
  item: ItemInstance<DiffNode>;
  checked: CheckedState;
  disabled: boolean;
}) {
  const { t } = useTranslation("diff");
  const node = item.getItemData();

  return (
    <span className="flex w-5 shrink-0 justify-center pl-1">
      {node.check !== null && (
        <Checkbox
          aria-label={t("check_label", { name: node.name })}
          checked={
            checked === CheckedState.Indeterminate
              ? "indeterminate"
              : checked === CheckedState.Checked
          }
          disabled={disabled}
          onClick={(event) => event.stopPropagation()}
          onKeyDown={(event) => event.stopPropagation()}
          onCheckedChange={() => void item.toggleCheckedState()}
        />
      )}
    </span>
  );
}

/** The column of the state: the icon of the action, what it means in the tooltip. */
function StatusCell({ look, label, marked }: { look: ActionLook; label: string; marked: boolean }) {
  const { icon: Icon, text } = look;

  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <span className="relative flex w-6 shrink-0 justify-center" aria-label={label}>
          {Icon && <Icon className={cn("size-3.5", text)} />}
          {marked && (
            <span className="absolute top-0 right-0.5 size-1.5 rounded-full bg-diff-conflict" />
          )}
        </span>
      </TooltipTrigger>
      <TooltipContent side="right">{label}</TooltipContent>
    </Tooltip>
  );
}

function KindIcon({ node, expanded }: { node: DiffNode; expanded: boolean }) {
  const className = "size-4 shrink-0 text-muted-foreground";
  switch (node.kind) {
    case "folder":
      return expanded ? <FolderOpen className={className} /> : <Folder className={className} />;
    case "link":
      return <Link2 className={className} />;
    case "file":
      return <File className={className} />;
  }
}

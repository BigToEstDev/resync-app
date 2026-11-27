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
import type { CSSProperties } from "react";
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

import type { ChangeCounts, CheckState, DiffAction, DiffNode } from "../../domain/DiffNode";
import { actionLook } from "./actionLook";
import { ChangeCountsView } from "./ChangeCountsView";

/** The checkbox of the tree as the core names it; `null` - none. */
function checkOf(node: DiffNode, checked: CheckedState): CheckState | null {
  if (node.check === null) return null;
  if (checked === CheckedState.Checked) return "excluded";
  return checked === CheckedState.Indeterminate ? "partial" : "included";
}

/** The indent of one level of the tree, in pixels. */
const INDENT_PX = 16;

/**
 * One row of the tree: the status column - the checkbox «exclude» and the action, the name with its level, the
 * counts of a folder. The whole row is tinted by the action while it is synced; a skipped, unchanged,
 * excluded or partly excluded node is not. An excluded one looks left out - as one in a filter: no action,
 * no counts, grey; a folder shows the counts of what is included in it (`included`), a partly excluded one
 * to delete - no action: it stays. `checkable` - the checkbox can be clicked now.
 *
 * A right click - the menu «add to filter»: none for a node already in a filter or still loading; not
 * active for a link or an unreadable one, or unless `filterable` - a node can be added now. `adding` -
 * this one is being added.
 */
export function DiffRow({
  item,
  style,
  checkable,
  included,
  filterable,
  adding,
  onAddToFilter,
}: {
  item: ItemInstance<DiffNode>;
  style: CSSProperties;
  checkable: boolean;
  included: ChangeCounts;
  filterable: boolean;
  adding: boolean;
  onAddToFilter: () => void;
}) {
  const node = item.getItemData();
  const checked = item.getCheckedState();
  const check = checkOf(node, checked);
  const look = actionLook(node.action, check);
  const folder = node.kind === "folder";
  // A clear checkbox - the node is synced
  const tinted = look.row && checked === CheckedState.Unchecked;
  const menu = filterMenu(node, filterable);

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
      <StatusCell action={node.action} check={check} />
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
        {(item.isLoading() || adding) && (
          <LoaderCircle className="size-3.5 shrink-0 animate-spin text-muted-foreground" />
        )}
      </span>
      {folder && check !== "excluded" && <ChangeCountsView counts={included} />}
    </div>
  );
  if (menu === "none") return row;
  return (
    <ContextMenu>
      <ContextMenuTrigger asChild>{row}</ContextMenuTrigger>
      <FilterMenu disabled={menu === "disabled"} onAdd={onAddToFilter} />
    </ContextMenu>
  );
}

/** Whether the menu of the node is there and its item active. */
function filterMenu(node: DiffNode, filterable: boolean): "none" | "disabled" | "active" {
  const { action } = node;
  // A loading row has no node yet
  if (node.id < 0 || (action.type === "skip" && action.reason === "filtered")) return "none";
  if (node.kind === "link" || action.type === "skip" || !filterable) return "disabled";
  return "active";
}

function FilterMenu({ disabled, onAdd }: { disabled: boolean; onAdd: () => void }) {
  const { t } = useTranslation("diff");

  return (
    <ContextMenuContent>
      <ContextMenuItem disabled={disabled} onSelect={onAdd}>
        <ListFilterPlus />
        {t("add_to_filter")}
      </ContextMenuItem>
    </ContextMenuContent>
  );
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
function StatusCell({ action, check }: { action: DiffAction; check: CheckState | null }) {
  const { t } = useTranslation("diff");
  const { icon: Icon, text } = actionLook(action, check);
  const label =
    check === "excluded"
      ? t("status_excluded")
      : check === "partial" && action.type === "delete"
        ? t("status_delete_partial")
        : statusLabel(t, action);

  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <span className="flex w-6 shrink-0 justify-center" aria-label={label}>
          {Icon && <Icon className={cn("size-3.5", text)} />}
        </span>
      </TooltipTrigger>
      <TooltipContent side="right">{label}</TooltipContent>
    </Tooltip>
  );
}

function statusLabel(t: ReturnType<typeof useTranslation<"diff">>["t"], action: DiffAction) {
  switch (action.type) {
    case "add":
      return t("status_add");
    case "delete":
      return t("status_delete");
    case "update":
      return t("status_update");
    case "unchanged":
      return t("status_unchanged");
    case "skip":
      switch (action.reason) {
        case "link":
          return t("skip_link");
        case "unreadable":
          return t("skip_unreadable", { message: action.message });
        case "filtered":
          return t("skip_filtered");
      }
  }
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

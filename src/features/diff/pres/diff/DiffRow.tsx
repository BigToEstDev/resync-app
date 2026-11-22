import type { ItemInstance } from "@headless-tree/core";
import { ChevronRight, File, Folder, FolderOpen, Link2, LoaderCircle } from "lucide-react";
import type { CSSProperties } from "react";
import { useTranslation } from "react-i18next";

import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { cn } from "@/lib/utils";

import type { DiffAction, DiffNode } from "../../domain/DiffNode";
import { actionLook } from "./actionLook";
import { ChangeCountsView } from "./ChangeCountsView";

/** The indent of one level of the tree, in pixels. */
const INDENT_PX = 16;

/**
 * One row of the tree: the status column, the name with its level, the counts of a folder. The whole row
 * is tinted by the action; a skipped or unchanged node is not.
 */
export function DiffRow({ item, style }: { item: ItemInstance<DiffNode>; style: CSSProperties }) {
  const node = item.getItemData();
  const look = actionLook(node.action);
  const folder = node.kind === "folder";

  return (
    <div
      {...item.getProps()}
      style={style}
      className={cn(
        "flex cursor-default items-center gap-2 rounded-md pr-2 text-sm outline-none select-none",
        look.row,
        !look.row && "hover:bg-muted",
        item.isFocused() && "ring-1 ring-ring/50 ring-inset",
      )}
    >
      <StatusCell action={node.action} />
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
        <span className="truncate">{node.name}</span>
        {item.isLoading() && (
          <LoaderCircle className="size-3.5 shrink-0 animate-spin text-muted-foreground" />
        )}
      </span>
      {folder && <ChangeCountsView counts={node.changes} />}
    </div>
  );
}

/** The column of the state: the icon of the action, what it means in the tooltip. */
function StatusCell({ action }: { action: DiffAction }) {
  const { t } = useTranslation("diff");
  const { icon: Icon, text } = actionLook(action);
  const label = statusLabel(t, action);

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
      return action.reason === "link"
        ? t("skip_link")
        : t("skip_unreadable", { message: action.message });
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

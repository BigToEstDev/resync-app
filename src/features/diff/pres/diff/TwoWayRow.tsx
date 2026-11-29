import { ArrowLeft, ArrowRight, Undo2 } from "lucide-react";
import { useTranslation } from "react-i18next";

import { ContextMenuItem, ContextMenuSeparator } from "@/components/ui/context-menu";

import type { DiffAction, DiffNode, Side } from "../../domain/DiffNode";
import { twoWayLook } from "./actionLook";
import { FilterMenuItem, RowFrame, type RowProps } from "./RowFrame";
import { checkOf, commonLabel, filterMenu, type Translate } from "./rowParts";

/**
 * A row of a two-way diff: the icon is the side the action is done on - → the destination, ← the source
 * - in the color of its kind; a conflict - its own icon until its version is chosen, then the arrow with a
 * dot. A right click on a conflict - keep the version of the source, of the destination, or back to the
 * conflict; on any node - «add to filter». `resolving` - its version is being chosen.
 */
export function TwoWayRow({
  item,
  style,
  checkable,
  included,
  editable,
  adding,
  onAddToFilter,
  resolving,
  onResolve,
}: RowProps & { resolving: boolean; onResolve: (winner: Side | null) => void }) {
  const { t } = useTranslation("diff");
  const node = item.getItemData();
  const check = checkOf(node, item.getCheckedState());
  const filter = filterMenu(node, editable);
  const conflict = node.id >= 0 && node.conflict !== null;

  const filterItem =
    filter === "none" ? null : (
      <FilterMenuItem disabled={filter === "disabled"} onAdd={onAddToFilter} />
    );
  const menu =
    conflict || filterItem ? (
      <>
        {conflict && <ConflictMenuItems node={node} editable={editable} onResolve={onResolve} />}
        {conflict && filterItem && <ContextMenuSeparator />}
        {filterItem}
      </>
    ) : null;

  return (
    <RowFrame
      item={item}
      style={style}
      checkable={checkable}
      included={included}
      direction="twoWay"
      look={twoWayLook(node.action, check)}
      label={commonLabel(t, node.action, check) ?? actionLabel(t, node)}
      marked={conflict && node.action.type !== "conflict"}
      busy={adding || resolving}
      menu={menu}
    />
  );
}

/** The version kept is the side the update is not done on. */
function winnerOf(action: DiffAction): Side | null {
  return action.type === "update" ? other(action.side) : null;
}

function other(side: Side): Side {
  return side === "source" ? "destination" : "source";
}

function ConflictMenuItems({
  node,
  editable,
  onResolve,
}: {
  node: DiffNode;
  editable: boolean;
  onResolve: (winner: Side | null) => void;
}) {
  const { t } = useTranslation("diff");
  const winner = winnerOf(node.action);

  return (
    <>
      <ContextMenuItem
        disabled={!editable || winner === "source"}
        onSelect={() => onResolve("source")}
      >
        <ArrowRight />
        {t("conflict_keep_source")}
      </ContextMenuItem>
      <ContextMenuItem
        disabled={!editable || winner === "destination"}
        onSelect={() => onResolve("destination")}
      >
        <ArrowLeft />
        {t("conflict_keep_destination")}
      </ContextMenuItem>
      <ContextMenuItem
        disabled={!editable || node.action.type === "conflict"}
        onSelect={() => onResolve(null)}
      >
        <Undo2 />
        {t("conflict_reset")}
      </ContextMenuItem>
    </>
  );
}

function actionLabel(t: Translate, node: DiffNode): string {
  const { action } = node;
  switch (action.type) {
    case "add":
      return t(`status_add_to_${action.side}`);
    case "delete":
      return t(`status_delete_in_${action.side}`);
    case "update":
      return node.conflict !== null
        ? t(`status_resolved_${other(action.side)}`)
        : t(`status_update_in_${action.side}`);
    case "conflict":
      return t(
        action.kind === "bothChanged" ? "status_conflict_both_changed" : "status_conflict_both_new",
      );
    default:
      return "";
  }
}

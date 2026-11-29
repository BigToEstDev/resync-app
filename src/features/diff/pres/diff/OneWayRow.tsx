import { useTranslation } from "react-i18next";

import type { DiffAction } from "../../domain/DiffNode";
import { oneWayLook } from "./actionLook";
import { FilterMenuItem, RowFrame, type RowProps } from "./RowFrame";
import { checkOf, commonLabel, filterMenu, type Translate } from "./rowParts";

/**
 * A row of a one-way diff: the action is done on the destination - its icon is the kind (added, deleted,
 * replaced). A right click - «add to filter».
 */
export function OneWayRow({
  item,
  style,
  checkable,
  included,
  editable,
  adding,
  onAddToFilter,
}: RowProps) {
  const { t } = useTranslation("diff");
  const node = item.getItemData();
  const check = checkOf(node, item.getCheckedState());
  const menu = filterMenu(node, editable);

  return (
    <RowFrame
      item={item}
      style={style}
      checkable={checkable}
      included={included}
      direction="oneWay"
      look={oneWayLook(node.action, check)}
      label={commonLabel(t, node.action, check) ?? actionLabel(t, node.action)}
      busy={adding}
      menu={
        menu === "none" ? null : (
          <FilterMenuItem disabled={menu === "disabled"} onAdd={onAddToFilter} />
        )
      }
    />
  );
}

function actionLabel(t: Translate, action: DiffAction): string {
  switch (action.type) {
    case "add":
      return t("status_add");
    case "delete":
      return t("status_delete");
    case "update":
      return t("status_update");
    default:
      return "";
  }
}

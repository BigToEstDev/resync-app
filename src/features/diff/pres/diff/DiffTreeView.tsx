import {
  asyncDataLoaderFeature,
  hotkeysCoreFeature,
  selectionFeature,
  type ItemInstance,
} from "@headless-tree/core";
import { useTree } from "@headless-tree/react";
import { useVirtualizer, type Virtualizer } from "@tanstack/react-virtual";
import { useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";

import { ScrollArea } from "@/components/ui/scroll-area";

import { ROOT_NODE_ID, type DiffNode } from "../../domain/DiffNode";
import { DiffRow } from "./DiffRow";
import type { DiffProcessor } from "./DiffProcessor";

/** The height of a row, in pixels: the rows are not measured. */
const ROW_HEIGHT_PX = 28;
/** The rows rendered beyond the visible ones on each side: no blank edge on a quick scroll. */
const OVERSCAN_ROWS = 20;

const ROOT_ID = String(ROOT_NODE_ID);

/**
 * The tree of one diff, loaded folder by folder as they open; only the visible rows are rendered. Made
 * anew for every build (`key`); `showAll` reloads the open folders in place.
 */
export function DiffTreeView({
  root,
  showAll,
  processor,
}: {
  root: DiffNode;
  showAll: boolean;
  processor: DiffProcessor;
}) {
  const { t } = useTranslation(["diff", "shell"]);
  const scrollRef = useRef<HTMLDivElement>(null);
  const virtualizerRef = useRef<Virtualizer<HTMLDivElement, Element> | null>(null);

  const tree = useTree<DiffNode>({
    rootItemId: ROOT_ID,
    getItemName: (item) => item.getItemData().name,
    isItemFolder: (item) => isOpenable(item.getItemData()),
    createLoadingItemData: () => loadingNode(t("loading_item")),
    dataLoader: {
      // The data of every node but the root comes with its parent's children
      getItem: (id) => (id === ROOT_ID ? root : loadingNode(t("loading_item"))),
      getChildrenWithData: async (id) => {
        const children = await processor.children(Number(id));
        return children.map((node) => ({ id: String(node.id), data: node }));
      },
    },
    scrollToItem: (item) => virtualizerRef.current?.scrollToIndex(item.getItemMeta().index),
    features: [asyncDataLoaderFeature, selectionFeature, hotkeysCoreFeature],
  });

  // The open folders get their children anew with or without the unchanged ones; the old stay meanwhile
  const shownAll = useRef(showAll);
  useEffect(() => {
    if (shownAll.current === showAll) return;
    shownAll.current = showAll;
    for (const id of [ROOT_ID, ...tree.getState().expandedItems]) {
      void tree.getItemInstance(id).invalidateChildrenIds(true);
    }
  }, [showAll, tree]);

  const items = tree.getItems();
  // eslint-disable-next-line react-hooks/incompatible-library -- the virtualizer is read in render only
  const virtualizer = useVirtualizer({
    count: items.length,
    getScrollElement: () => scrollRef.current,
    estimateSize: () => ROW_HEIGHT_PX,
    overscan: OVERSCAN_ROWS,
  });
  virtualizerRef.current = virtualizer;

  return (
    // The scrollbar lies over the content: the rows keep clear of it
    <ScrollArea viewportRef={scrollRef} className="min-h-0 flex-1">
      <div className="pr-3">
        <div
          {...tree.getContainerProps(t("shell:tree_title"))}
          className="relative w-full outline-none"
          style={{ height: virtualizer.getTotalSize() }}
        >
          {virtualizer.getVirtualItems().map((row) => {
            const item: ItemInstance<DiffNode> | undefined = items[row.index];
            if (!item) return null;
            return (
              <DiffRow
                key={item.getId()}
                item={item}
                style={{
                  position: "absolute",
                  top: 0,
                  left: 0,
                  width: "100%",
                  height: ROW_HEIGHT_PX,
                  transform: `translateY(${row.start}px)`,
                }}
              />
            );
          })}
        </div>
      </div>
    </ScrollArea>
  );
}

function isOpenable(node: DiffNode): boolean {
  return node.kind === "folder" && node.hasChildren;
}

/** The look of a node whose data is on its way. */
function loadingNode(name: string): DiffNode {
  return {
    id: -1,
    name,
    kind: "file",
    action: { type: "unchanged" },
    source: null,
    destination: null,
    changes: { add: 0, delete: 0, update: 0, skip: 0 },
    hasChildren: false,
  };
}

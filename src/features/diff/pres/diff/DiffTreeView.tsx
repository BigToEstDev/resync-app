import {
  asyncDataLoaderFeature,
  CheckedState,
  checkboxesFeature,
  hotkeysCoreFeature,
  selectionFeature,
  type FeatureImplementation,
  type ItemInstance,
} from "@headless-tree/core";
import { useTree } from "@headless-tree/react";
import { useVirtualizer, type Virtualizer } from "@tanstack/react-virtual";
import {
  Fragment,
  useEffect,
  useMemo,
  useRef,
  useState,
  type CSSProperties,
  type ReactNode,
} from "react";
import { useTranslation } from "react-i18next";

import { ScrollArea } from "@/components/ui/scroll-area";

import { NO_CHANGES, ROOT_NODE_ID, type CheckState, type DiffNode } from "../../domain/DiffNode";
import type { DiffProcessor } from "./DiffProcessor";
import type { DiffState } from "./DiffState";

/** The height of a row, in pixels: the rows are not measured. */
const ROW_HEIGHT_PX = 28;
/** The rows rendered beyond the visible ones on each side: no blank edge on a quick scroll. */
const OVERSCAN_ROWS = 20;

const ROOT_ID = String(ROOT_NODE_ID);

/**
 * The tree of one diff, loaded folder by folder as they open; only the visible rows are rendered. Made
 * anew for every build (`key`); `showAll` reloads the open folders in place. Opens as it was left: the
 * same folders open, scrolled to the same place - once they are loaded again.
 *
 * The checkboxes mark what is excluded. They are the core's (`checks`): the tree only shows them and sends a click - its own
 * propagation would load every folder below a clicked one. `reload` - the folders loaded anew: the open
 * ones of them and the root.
 *
 * The frame only: a row is drawn by `renderRow` - each way of the diff has its own.
 */
export function DiffTreeView({
  root,
  run,
  showAll,
  checks,
  reload,
  processor,
  renderRow,
}: {
  root: DiffNode;
  run: number;
  showAll: boolean;
  checks: Record<number, CheckState | null>;
  reload: DiffState["reload"];
  processor: DiffProcessor;
  renderRow: (item: ItemInstance<DiffNode>, style: CSSProperties) => ReactNode;
}) {
  const { t } = useTranslation(["diff", "shell"]);
  const scrollRef = useRef<HTMLDivElement>(null);
  const virtualizerRef = useRef<Virtualizer<HTMLDivElement, Element> | null>(null);

  const checksRef = useRef(checks);
  checksRef.current = checks;
  const checksFromCore = useMemo(() => coreChecks(checksRef, processor), [processor]);

  const [left] = useState(() => processor.treeView(run));
  const [expanded, setExpanded] = useState(left.expanded);
  useEffect(() => processor.rememberExpanded(run, expanded), [expanded, processor, run]);

  const tree = useTree<DiffNode>({
    rootItemId: ROOT_ID,
    state: { expandedItems: expanded },
    setExpandedItems: setExpanded,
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
    propagateCheckedState: false,
    canCheckFolders: true,
    features: [
      asyncDataLoaderFeature,
      selectionFeature,
      checkboxesFeature,
      checksFromCore,
      hotkeysCoreFeature,
    ],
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

  // The version of a conflict chosen: the folder it is in and, open, the node itself get their children anew
  const reloaded = useRef(reload?.seq ?? 0);
  useEffect(() => {
    if (!reload || reloaded.current === reload.seq) return;
    reloaded.current = reload.seq;
    const open = new Set([ROOT_ID, ...tree.getState().expandedItems]);
    for (const id of reload.folders.map(String).filter((id) => open.has(id))) {
      void tree.getItemInstance(id).invalidateChildrenIds(true);
    }
  }, [reload, tree]);

  const items = tree.getItems();
  // eslint-disable-next-line react-hooks/incompatible-library -- the virtualizer is read in render only
  const virtualizer = useVirtualizer({
    count: items.length,
    getScrollElement: () => scrollRef.current,
    estimateSize: () => ROW_HEIGHT_PX,
    overscan: OVERSCAN_ROWS,
  });
  virtualizerRef.current = virtualizer;

  // The scroll is restored once the open folders are loaded and the tree is tall enough for it; until
  // then the scroll is not remembered - it is ours, not the user's
  const pendingScroll = useRef<number | null>(left.scrollTop > 0 ? left.scrollTop : null);
  useEffect(() => {
    const viewport = scrollRef.current;
    const target = pendingScroll.current;
    if (!viewport || target === null) return;
    viewport.scrollTop = target;
    const reached = Math.abs(viewport.scrollTop - target) < 1;
    if (reached || tree.getState().loadingItemChildrens.length === 0) pendingScroll.current = null;
  });
  useEffect(() => {
    const viewport = scrollRef.current;
    if (!viewport) return;
    const remember = () => {
      if (pendingScroll.current === null) processor.rememberScroll(run, viewport.scrollTop);
    };
    viewport.addEventListener("scroll", remember, { passive: true });
    return () => viewport.removeEventListener("scroll", remember);
  }, [processor, run]);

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
              <Fragment key={item.getId()}>
                {renderRow(item, {
                  position: "absolute",
                  top: 0,
                  left: 0,
                  width: "100%",
                  height: ROW_HEIGHT_PX,
                  transform: `translateY(${row.start}px)`,
                })}
              </Fragment>
            );
          })}
        </div>
      </div>
    </ScrollArea>
  );
}

/** The checkbox marks what is left out: checked - excluded, clear - synced. */
const CHECKED_STATES: Record<CheckState, CheckedState> = {
  included: CheckedState.Unchecked,
  excluded: CheckedState.Checked,
  partial: CheckedState.Indeterminate,
};

/** The checkboxes of `checksFeature` read from the core's states; a click goes to the core. */
function coreChecks(
  checks: { readonly current: Record<number, CheckState | null> },
  processor: DiffProcessor,
): FeatureImplementation<DiffNode> {
  return {
    key: "core-checks",
    overwrites: ["checkboxes"],
    itemInstance: {
      getCheckedState: ({ item }) => {
        const check = checks.current[Number(item.getId())] ?? null;
        return check === null ? CheckedState.Unchecked : CHECKED_STATES[check];
      },
      toggleCheckedState: ({ item }) => processor.toggle(Number(item.getId())),
    },
  };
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
    changes: NO_CHANGES,
    included: NO_CHANGES,
    hasChildren: false,
    check: null,
    conflict: null,
  };
}

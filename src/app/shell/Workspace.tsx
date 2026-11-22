import type { ReactNode } from "react";
import { useDefaultLayout } from "react-resizable-panels";
import { useTranslation } from "react-i18next";

import { Section } from "@/components/shell/Section";
import { ResizableHandle, ResizablePanel, ResizablePanelGroup } from "@/components/ui/resizable";
import { ScrollArea } from "@/components/ui/scroll-area";

import { CARD_PANEL, TREE_PANEL_ID, WORKSPACE_LAYOUT_ID } from "./layout";

/**
 * The card of the sync (section 3) on the left and the tree of differences (section 1) on the right, with
 * a draggable border between them. The width is kept between launches (localStorage of the webview).
 *
 * `card` / `tree` - the card and the diff of the active profile; none - the section is empty, with its
 * title only. `cardActions` - the main action of the card, pinned to the bottom of its section: it stays
 * in view however long the card is, and does not move when the card grows.
 */
export function Workspace({
  card,
  cardActions,
  tree,
}: {
  card?: ReactNode;
  cardActions?: ReactNode;
  tree?: ReactNode;
}) {
  const { t } = useTranslation("shell");
  const { defaultLayout, onLayoutChanged } = useDefaultLayout({ id: WORKSPACE_LAYOUT_ID });

  return (
    <ResizablePanelGroup
      id={WORKSPACE_LAYOUT_ID}
      orientation="horizontal"
      defaultLayout={defaultLayout}
      onLayoutChanged={onLayoutChanged}
    >
      <ResizablePanel
        id={CARD_PANEL.id}
        defaultSize={CARD_PANEL.defaultSize}
        minSize={CARD_PANEL.minSize}
        maxSize={CARD_PANEL.maxSize}
      >
        <Section className="flex h-full flex-col">
          <ScrollArea className="min-h-0 flex-1">
            <div className="p-4">
              {card ?? <h2 className="text-sm text-muted-foreground">{t("card_title")}</h2>}
            </div>
          </ScrollArea>
          {cardActions && <div className="shrink-0 p-4 pt-0">{cardActions}</div>}
        </Section>
      </ResizablePanel>

      <ResizableHandle className="w-shell bg-transparent" />

      <ResizablePanel id={TREE_PANEL_ID}>
        <Section className="flex h-full flex-col p-4">
          {tree ?? (
            <>
              <h2 className="text-sm text-muted-foreground">{t("tree_title")}</h2>
              <p className="m-auto text-sm text-muted-foreground">{t("tree_empty")}</p>
            </>
          )}
        </Section>
      </ResizablePanel>
    </ResizablePanelGroup>
  );
}

import { useEffect, useRef, type KeyboardEvent } from "react";
import { useSortable } from "@dnd-kit/sortable";
import { CSS } from "@dnd-kit/utilities";
import { X } from "lucide-react";
import { useTranslation } from "react-i18next";

import { cn } from "@/lib/utils";

import type { Profile } from "../../domain/Profile";

/**
 * One tab: the name selects the profile, the cross on its right asks to delete it. The whole tab is
 * dragged to another place (`TabsDnd`); from the keyboard - Ctrl+Shift+Left / Right on the name.
 * `locked` - a profile is synced: another tab is not opened, none is deleted.
 */
export function ProfileTab({
  profile,
  index,
  active,
  locked,
  onSelect,
  onDelete,
  onMoveBy,
}: {
  profile: Profile;
  /** The place in the strip: the active tab is scrolled into view when it moves too. */
  index: number;
  active: boolean;
  locked: boolean;
  onSelect: () => void;
  onDelete: () => void;
  onMoveBy: (step: number) => void;
}) {
  const { t } = useTranslation("profiles");
  // Only the pointer listeners: the keyboard moves the tab by its own keys, so Space and Enter stay a click
  const { setNodeRef, listeners, transform, transition, isDragging } = useSortable({
    id: profile.id,
  });

  const node = useRef<HTMLDivElement | null>(null);
  const setRef = (element: HTMLDivElement | null) => {
    node.current = element;
    setNodeRef(element);
  };

  // The active tab is always seen: after the start, a click, a new profile, a move
  useEffect(() => {
    if (!active) return;
    node.current?.scrollIntoView({ block: "nearest", inline: "nearest", behavior: "smooth" });
  }, [active, index]);

  const onKeyDown = (event: KeyboardEvent) => {
    if (!event.ctrlKey || !event.shiftKey) return;
    if (event.key === "ArrowLeft" || event.key === "ArrowRight") {
      event.preventDefault();
      onMoveBy(event.key === "ArrowLeft" ? -1 : 1);
    }
  };

  return (
    <div
      ref={setRef}
      style={{ transform: CSS.Translate.toString(transform), transition }}
      {...listeners}
      className={cn(
        "flex h-7 shrink-0 items-center rounded-(--radius-tab) text-sm transition-colors",
        active
          ? "bg-secondary text-secondary-foreground"
          : "text-muted-foreground hover:bg-muted hover:text-foreground",
        isDragging && "z-10 cursor-grabbing shadow-md",
      )}
    >
      <button
        type="button"
        role="tab"
        aria-selected={active}
        aria-keyshortcuts="Control+Shift+ArrowLeft Control+Shift+ArrowRight"
        onClick={onSelect}
        onKeyDown={onKeyDown}
        disabled={locked && !active}
        title={locked && !active ? t("locked_while_sync") : profile.name}
        className="h-full max-w-48 truncate rounded-(--radius-tab) pr-1 pl-2.5 outline-none focus-visible:ring-2 focus-visible:ring-ring/50 disabled:cursor-not-allowed disabled:opacity-50"
      >
        {profile.name}
      </button>
      <button
        type="button"
        aria-label={t("tab_delete")}
        title={locked ? t("locked_while_sync") : t("tab_delete")}
        disabled={locked}
        onClick={onDelete}
        className="mr-1 flex size-5 items-center justify-center rounded-sm opacity-70 outline-none hover:bg-foreground/10 hover:opacity-100 focus-visible:ring-2 focus-visible:ring-ring/50 disabled:pointer-events-none disabled:opacity-30"
      >
        <X className="size-3.5" />
      </button>
    </div>
  );
}

import type { ReactNode } from "react";
import {
  closestCenter,
  DndContext,
  PointerSensor,
  useSensor,
  useSensors,
  type Announcements,
  type DragEndEvent,
} from "@dnd-kit/core";
import { restrictToHorizontalAxis } from "@dnd-kit/modifiers";
import { horizontalListSortingStrategy, SortableContext } from "@dnd-kit/sortable";
import { useTranslation } from "react-i18next";

import type { Profile } from "../../domain/Profile";

/** How far the pointer moves with the button down before a tab is dragged: less is still a click. */
const DRAG_START_DISTANCE_PX = 5;

/**
 * Dragging the tabs to another place, along the strip only. `onMove(id, targetId)` - the tab `id` was
 * dropped where the tab `targetId` is.
 */
export function TabsDnd({
  profiles,
  onMove,
  children,
}: {
  profiles: Profile[];
  onMove: (id: string, targetId: string) => void;
  children: ReactNode;
}) {
  const { t } = useTranslation("profiles");
  const sensors = useSensors(
    useSensor(PointerSensor, { activationConstraint: { distance: DRAG_START_DISTANCE_PX } }),
  );

  const nameOf = (id: string | number) => profiles.find((p) => p.id === id)?.name ?? "";
  const announcements: Announcements = {
    onDragStart: ({ active }) => t("dnd_start", { name: nameOf(active.id) }),
    onDragOver: ({ active, over }) =>
      over ? t("dnd_over", { name: nameOf(active.id), target: nameOf(over.id) }) : undefined,
    onDragEnd: ({ active }) => t("dnd_end", { name: nameOf(active.id) }),
    onDragCancel: ({ active }) => t("dnd_cancel", { name: nameOf(active.id) }),
  };

  const onDragEnd = ({ active, over }: DragEndEvent) => {
    if (over && active.id !== over.id) onMove(String(active.id), String(over.id));
  };

  return (
    <DndContext
      sensors={sensors}
      collisionDetection={closestCenter}
      modifiers={[restrictToHorizontalAxis]}
      accessibility={{
        announcements,
        screenReaderInstructions: { draggable: t("dnd_instructions") },
      }}
      onDragEnd={onDragEnd}
    >
      <SortableContext items={profiles.map((p) => p.id)} strategy={horizontalListSortingStrategy}>
        {children}
      </SortableContext>
    </DndContext>
  );
}

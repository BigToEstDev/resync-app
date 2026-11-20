import { X } from "lucide-react";
import { useTranslation } from "react-i18next";

import { cn } from "@/lib/utils";

import type { Profile } from "../../domain/Profile";

/** One tab: the name selects the profile, the cross on its right asks to delete it. */
export function ProfileTab({
  profile,
  active,
  onSelect,
  onDelete,
}: {
  profile: Profile;
  active: boolean;
  onSelect: () => void;
  onDelete: () => void;
}) {
  const { t } = useTranslation("profiles");

  return (
    <div
      className={cn(
        "flex h-7 shrink-0 items-center rounded-(--radius-tab) text-sm transition-colors",
        active
          ? "bg-secondary text-secondary-foreground"
          : "text-muted-foreground hover:bg-muted hover:text-foreground",
      )}
    >
      <button
        type="button"
        role="tab"
        aria-selected={active}
        onClick={onSelect}
        title={profile.name}
        className="h-full max-w-48 truncate rounded-(--radius-tab) pr-1 pl-2.5 outline-none focus-visible:ring-2 focus-visible:ring-ring/50"
      >
        {profile.name}
      </button>
      <button
        type="button"
        aria-label={t("tab_delete")}
        title={t("tab_delete")}
        onClick={onDelete}
        className="mr-1 flex size-5 items-center justify-center rounded-sm opacity-70 outline-none hover:bg-foreground/10 hover:opacity-100 focus-visible:ring-2 focus-visible:ring-ring/50"
      >
        <X className="size-3.5" />
      </button>
    </div>
  );
}

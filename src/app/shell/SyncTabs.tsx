import { Plus } from "lucide-react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";

import { Section } from "./Section";
import { ShellIconButton } from "./ShellIconButton";

/**
 * The open syncs (section 2). A placeholder for now: one tab and the `+` without behaviour - the tabs
 * come with the sync card.
 */
export function SyncTabs() {
  const { t } = useTranslation("shell");

  return (
    <Section className="flex shrink-0 items-center gap-1 rounded-(--radius-section-top) p-1">
      <div role="tablist" className="flex flex-1 items-center gap-1 overflow-x-auto">
        <Button
          role="tab"
          aria-selected
          variant="secondary"
          size="sm"
          className="rounded-(--radius-tab)"
        >
          {t("tabs_new")}
        </Button>
      </div>
      <ShellIconButton icon={Plus} label={t("tabs_new")} />
    </Section>
  );
}

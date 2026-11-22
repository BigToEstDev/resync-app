import { GitCompareArrows, LoaderCircle } from "lucide-react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";

import type { DiffProcessor } from "./DiffProcessor";
import type { DiffState } from "./DiffState";

/** The button of the card: shows the differences; while they are built - the progress and the cancel. */
export function DiffButton({ state, processor }: { state: DiffState; processor: DiffProcessor }) {
  const { t } = useTranslation(["diff", "common"]);
  const { status } = state;

  if (status.type === "building") {
    return (
      <div className="flex gap-2">
        <Button className="min-w-0 flex-1" disabled aria-busy>
          <LoaderCircle className="animate-spin" />
          <span className="truncate">{t("scanning", { count: status.scanned })}</span>
        </Button>
        <Button variant="outline" onClick={() => void processor.reset()}>
          {t("common:action_cancel")}
        </Button>
      </div>
    );
  }

  return (
    <Button
      className="w-full"
      // The kept diff is asked for: a build now would replace it
      disabled={status.type === "loading"}
      onClick={() => void processor.build()}
    >
      <GitCompareArrows />
      {t("show_differences")}
    </Button>
  );
}

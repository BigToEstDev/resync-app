import { useTranslation } from "react-i18next";

import { cn } from "@/lib/utils";

import type { ChangeCounts } from "../../domain/DiffNode";
import { COUNT_LOOKS } from "./actionLook";

const ORDER = ["add", "delete", "update", "skip"] as const;

/** `+3 −1 ~2 !1` - the counts that are not zero, each in the color of its action. */
export function ChangeCountsView({
  counts,
  className,
}: {
  counts: ChangeCounts;
  className?: string;
}) {
  const { t } = useTranslation("diff");

  return (
    <span
      className={cn("flex shrink-0 gap-2 text-xs tabular-nums", className)}
      aria-label={t("changes_label", { ...counts })}
    >
      {ORDER.filter((key) => counts[key] > 0).map((key) => (
        <span key={key} className={COUNT_LOOKS[key].text} aria-hidden>
          {COUNT_LOOKS[key].sign}
          {counts[key]}
        </span>
      ))}
    </span>
  );
}

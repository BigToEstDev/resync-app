import { useTranslation } from "react-i18next";

import { cn } from "@/lib/utils";

import type { ChangeCounts, DiffDirection } from "../../domain/DiffNode";
import { ONE_WAY_COUNTS, TWO_WAY_COUNTS } from "./actionLook";

/**
 * The counts that are not zero, each in its color: one way by the kind - `+3 −1 ~2 !1`; two ways by the
 * side, with the conflicts - `→3 ←2 ≠1 !1`.
 */
export function ChangeCountsView({
  counts,
  direction,
  className,
}: {
  counts: ChangeCounts;
  direction: DiffDirection;
  className?: string;
}) {
  const { t } = useTranslation("diff");
  const twoWay = direction === "twoWay";
  const looks = twoWay ? TWO_WAY_COUNTS : ONE_WAY_COUNTS;

  return (
    <span
      className={cn("flex shrink-0 gap-2 text-xs tabular-nums", className)}
      aria-label={t(twoWay ? "changes_label_two_way" : "changes_label", { ...counts })}
    >
      {looks
        .filter(({ key }) => counts[key] > 0)
        .map(({ key, sign, text }) => (
          <span key={key} className={text} aria-hidden>
            {sign}
            {counts[key]}
          </span>
        ))}
    </span>
  );
}

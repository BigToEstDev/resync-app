import type { TFunction } from "i18next";

import type { FilterFailureKind } from "../../domain/FilterFailure";

/** The text of a refused change of a filter for the user. */
export function filterFailureText(
  t: TFunction<["filter", "card", "common"]>,
  kind: FilterFailureKind,
): string {
  switch (kind) {
    case "filterMissing":
      return t("error_missing");
    case "filterNotFolder":
      return t("error_not_folder");
    case "filterDuplicate":
      return t("error_duplicate");
    case "filterInsideAdded":
      return t("error_inside_added");
    case "filterSourceNotChosen":
      return t("error_source_not_chosen");
    case "filterRoot":
      return t("error_root");
    case "filterOutside":
      return t("error_outside");
    case "folderUnreadable":
      return t("error_unreadable");
    case "syncBusy":
      return t("error_busy");
    case "notFound":
      return t("card:error_not_found");
    case "unexpected":
      return t("common:error_unexpected");
  }
}

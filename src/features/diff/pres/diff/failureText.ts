import type { TFunction } from "i18next";

import type { DiffFailureKind } from "../../domain/DiffFailure";

/** The text of a failed build or sync for the user; `path` - the folder that could not be read or made. */
export function failureText(
  t: TFunction<["diff", "card", "common"]>,
  kind: DiffFailureKind,
  path: string | null,
): string {
  switch (kind) {
    case "foldersNotChosen":
      return t("error_folders_not_chosen");
    case "sourceMissing":
      return t("error_source_missing");
    case "sourceNotFolder":
      return t("error_source_not_folder");
    case "destinationNotFolder":
      return t("error_destination_not_folder");
    case "folderUnreadable":
      return t("error_folder_unreadable", { path: path ?? "" });
    case "samePath":
      return t("card:error_same_path");
    case "nestedPath":
      return t("card:error_nested_path");
    case "notFound":
      return t("card:error_not_found");
    case "diffStale":
    case "diffOutdated":
      return t("error_diff_stale");
    case "syncBusy":
      return t("error_sync_busy");
    case "destinationUnavailable":
      return t("error_destination_unavailable", { path: path ?? "" });
    case "cancelled":
    case "diffNotReady":
    case "unexpected":
      return t("common:error_unexpected");
  }
}

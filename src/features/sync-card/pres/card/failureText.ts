import type { TFunction } from "i18next";

import type { SyncCardFailureKind } from "../../domain/SyncCardFailure";

/** The text of a failure of the card for the user. */
export function failureText(t: TFunction<["card", "common"]>, kind: SyncCardFailureKind): string {
  switch (kind) {
    case "samePath":
      return t("error_same_path");
    case "nestedPath":
      return t("error_nested_path");
    case "versionsSamePath":
      return t("error_versions_same_path");
    case "versionsNestedPath":
      return t("error_versions_nested_path");
    case "sourceFiltered":
    case "destinationFiltered":
      return t("error_filtered");
    case "notFound":
      return t("error_not_found");
    case "unexpected":
      return t("common:error_unexpected");
  }
}

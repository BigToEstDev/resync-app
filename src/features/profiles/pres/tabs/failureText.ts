import type { TFunction } from "i18next";

import { PROFILE_NAME_MAX, PROFILES_MAX } from "../../domain/Profile";
import type { ProfileFailureKind } from "../../domain/ProfileFailure";

/** The text of a failure for the user, in the dialogs of the tabs. */
export function failureText(
  t: TFunction<["profiles", "common"]>,
  kind: ProfileFailureKind,
): string {
  switch (kind) {
    case "emptyName":
      return t("error_empty_name");
    case "nameTooLong":
      return t("error_name_too_long", { max: PROFILE_NAME_MAX });
    case "duplicateName":
      return t("error_duplicate_name");
    case "limitReached":
      return t("error_limit_reached", { max: PROFILES_MAX });
    case "notFound":
      return t("error_not_found");
    case "unexpected":
      return t("common:error_unexpected");
  }
}

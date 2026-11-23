import type { TFunction } from "i18next";

import { PRESETS_MAX } from "../../domain/Preset";
import { PROFILE_NAME_MAX, PROFILES_MAX } from "../../domain/Profile";
import type { ProfileFailureKind } from "../../domain/ProfileFailure";

/** What failed: an operation on a profile (a tab) or on a preset. */
export type FailureSubject = "profile" | "preset";

/** The text of a failure for the user, in the dialogs of the tabs and of the presets. */
export function failureText(
  t: TFunction<["profiles", "common"]>,
  kind: ProfileFailureKind,
  subject: FailureSubject = "profile",
): string {
  const preset = subject === "preset";
  switch (kind) {
    case "emptyName":
      return t("error_empty_name");
    case "nameTooLong":
      return t("error_name_too_long", { max: PROFILE_NAME_MAX });
    case "duplicateName":
      return t(preset ? "error_duplicate_preset_name" : "error_duplicate_name");
    case "limitReached":
      return preset
        ? t("error_preset_limit_reached", { max: PRESETS_MAX })
        : t("error_limit_reached", { max: PROFILES_MAX });
    case "notFound":
      return t(preset ? "error_preset_not_found" : "error_not_found");
    case "syncBusy":
      return t("locked_while_sync");
    case "lastPreset":
      return t("error_last_preset");
    case "unexpected":
      return t("common:error_unexpected");
  }
}

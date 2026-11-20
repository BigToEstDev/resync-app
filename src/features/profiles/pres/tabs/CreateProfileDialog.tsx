import { LoaderCircle } from "lucide-react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";

import { PROFILE_NAME_MAX } from "../../domain/Profile";
import { failureText } from "./failureText";
import type { CreateDialogState } from "./ProfilesState";

const NAME_INPUT_ID = "profile-name";
const NAME_ERROR_ID = "profile-name-error";

/** The name of a new profile. Open while `dialog` is not null. */
export function CreateProfileDialog({
  dialog,
  onNameChange,
  onSubmit,
  onClose,
}: {
  dialog: CreateDialogState | null;
  onNameChange: (name: string) => void;
  onSubmit: () => void;
  onClose: () => void;
}) {
  const { t } = useTranslation(["profiles", "common"]);
  const submitting = dialog?.submitting ?? false;
  const error = dialog?.error ?? null;

  return (
    <Dialog open={dialog !== null} onOpenChange={(open) => !open && onClose()}>
      <DialogContent showCloseButton={!submitting} className="sm:max-w-md">
        <form
          className="grid gap-4"
          onSubmit={(event) => {
            event.preventDefault();
            onSubmit();
          }}
        >
          <DialogHeader>
            <DialogTitle>{t("new_profile")}</DialogTitle>
          </DialogHeader>

          <div className="grid gap-2">
            <Label htmlFor={NAME_INPUT_ID}>{t("create_name_label")}</Label>
            <Input
              id={NAME_INPUT_ID}
              autoFocus
              autoComplete="off"
              maxLength={PROFILE_NAME_MAX}
              placeholder={t("create_name_placeholder")}
              value={dialog?.name ?? ""}
              disabled={submitting}
              aria-invalid={error !== null}
              aria-describedby={error ? NAME_ERROR_ID : undefined}
              onChange={(event) => onNameChange(event.target.value)}
            />
            {error && (
              <p id={NAME_ERROR_ID} className="text-sm text-destructive">
                {failureText(t, error)}
              </p>
            )}
          </div>

          <DialogFooter>
            <Button type="button" variant="outline" disabled={submitting} onClick={onClose}>
              {t("common:action_cancel")}
            </Button>
            <Button type="submit" disabled={submitting || (dialog?.name.trim() ?? "") === ""}>
              {submitting && <LoaderCircle className="animate-spin" />}
              {t("common:action_create")}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}

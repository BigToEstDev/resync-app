import { LoaderCircle } from "lucide-react";
import { useTranslation } from "react-i18next";

import {
  AlertDialog,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import { Button } from "@/components/ui/button";

import { failureText } from "../shared/failureText";
import type { DeleteDialogState } from "./ProfilesState";

/**
 * The confirmation of deleting a profile. Open while `dialog` is not null.
 *
 * The delete is a plain button, not `AlertDialogAction`: that one closes the dialog at once, and this one
 * stays open with its spinner until the profile is gone - or shows why it is not.
 */
export function DeleteProfileDialog({
  dialog,
  onConfirm,
  onClose,
}: {
  dialog: DeleteDialogState | null;
  onConfirm: () => void;
  onClose: () => void;
}) {
  const { t } = useTranslation(["profiles", "common"]);
  const deleting = dialog?.deleting ?? false;

  return (
    <AlertDialog open={dialog !== null} onOpenChange={(open) => !open && onClose()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>
            {t("delete_title", { name: dialog?.profile.name ?? "" })}
          </AlertDialogTitle>
          <AlertDialogDescription>{t("delete_description")}</AlertDialogDescription>
        </AlertDialogHeader>
        {dialog?.error && (
          <p className="text-sm text-destructive">{failureText(t, dialog.error)}</p>
        )}
        <AlertDialogFooter>
          <AlertDialogCancel disabled={deleting}>{t("common:action_cancel")}</AlertDialogCancel>
          <Button variant="destructive" disabled={deleting} onClick={onConfirm}>
            {deleting && <LoaderCircle className="animate-spin" />}
            {t("common:action_delete")}
          </Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}

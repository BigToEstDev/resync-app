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

import type { ProfileFailureKind } from "../../domain/ProfileFailure";
import { failureText, type FailureSubject } from "./failureText";

/** The confirmation of deleting a profile or a preset; `null` in a state while it is closed. */
export interface DeleteDialogState {
  deleting: boolean;
  error: ProfileFailureKind | null;
}

/**
 * The confirmation of deleting a profile or a preset (`subject`). Open while `dialog` is not null.
 *
 * The delete is a plain button, not `AlertDialogAction`: that one closes the dialog at once, and this one
 * stays open with its spinner until it is gone - or shows why it is not.
 */
export function DeleteDialog({
  dialog,
  subject,
  title,
  description,
  onConfirm,
  onClose,
}: {
  dialog: DeleteDialogState | null;
  subject: FailureSubject;
  title: string;
  description: string;
  onConfirm: () => void;
  onClose: () => void;
}) {
  const { t } = useTranslation(["profiles", "common"]);
  const deleting = dialog?.deleting ?? false;

  return (
    <AlertDialog open={dialog !== null} onOpenChange={(open) => !open && onClose()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{title}</AlertDialogTitle>
          <AlertDialogDescription>{description}</AlertDialogDescription>
        </AlertDialogHeader>
        {dialog?.error && (
          <p className="text-sm text-destructive">{failureText(t, dialog.error, subject)}</p>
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

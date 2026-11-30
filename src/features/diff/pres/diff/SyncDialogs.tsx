import { useTranslation } from "react-i18next";

import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import { Button } from "@/components/ui/button";
import { ConfirmDialog } from "@/components/ui/confirm-dialog";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { ScrollArea } from "@/components/ui/scroll-area";

import type { SyncFailure } from "../../domain/SyncReport";
import type { DiffProcessor } from "./DiffProcessor";
import type { DiffDialog } from "./DiffState";

/**
 * The dialogs of a sync: what failed in it, that it did not start - the folders changed, or whether to
 * delete or replace much of a side.
 */
export function SyncDialogs({
  dialog,
  processor,
}: {
  dialog: DiffDialog | null;
  processor: DiffProcessor;
}) {
  return (
    <>
      <FailuresDialog
        failures={dialog?.type === "failures" ? dialog.failures : null}
        onClose={() => processor.closeDialog()}
      />
      <OutdatedDialog
        open={dialog?.type === "outdated"}
        onShowDifferences={() => void processor.build()}
        onClose={() => processor.closeDialog()}
      />
      <MassDeletionDialog
        count={dialog?.type === "massDeletion" ? dialog.count : null}
        onConfirm={() => void processor.confirmMassDeletion()}
        onClose={() => void processor.cancelMassDeletion()}
      />
    </>
  );
}

/** The nodes that were not synced, each with why. Open while `failures` is not null. */
function FailuresDialog({
  failures,
  onClose,
}: {
  failures: SyncFailure[] | null;
  onClose: () => void;
}) {
  const { t } = useTranslation(["diff", "common"]);

  return (
    <Dialog open={failures !== null} onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>{t("failures_title")}</DialogTitle>
          <DialogDescription>{t("failures_description")}</DialogDescription>
        </DialogHeader>
        <ScrollArea className="max-h-80">
          <ul className="grid gap-2 pr-3 text-sm">
            {failures?.map((failure) => (
              <li key={failure.path} className="grid gap-0.5">
                <span className="font-mono break-all">{failure.path}</span>
                <span className="text-muted-foreground">
                  {failure.type === "changed" ? t("failure_changed") : failure.message}
                </span>
              </li>
            ))}
          </ul>
        </ScrollArea>
        <DialogFooter>
          <Button onClick={onClose}>{t("common:action_close")}</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

/** The sync did not start: the folders are not what the differences showed. */
function OutdatedDialog({
  open,
  onShowDifferences,
  onClose,
}: {
  open: boolean;
  onShowDifferences: () => void;
  onClose: () => void;
}) {
  const { t } = useTranslation(["diff", "common"]);

  return (
    <AlertDialog open={open} onOpenChange={(next) => !next && onClose()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{t("outdated_title")}</AlertDialogTitle>
          <AlertDialogDescription>{t("outdated_description")}</AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>{t("common:action_cancel")}</AlertDialogCancel>
          <AlertDialogAction onClick={onShowDifferences}>{t("show_differences")}</AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}

/** The sync deletes or replaces `count` files - much of a side. Open while `count` is not null. */
function MassDeletionDialog({
  count,
  onConfirm,
  onClose,
}: {
  count: number | null;
  onConfirm: () => void;
  onClose: () => void;
}) {
  const { t } = useTranslation("diff");

  return (
    <ConfirmDialog
      open={count !== null}
      title={t("mass_deletion_title")}
      description={t("mass_deletion_description", { count: count ?? 0 })}
      onConfirm={onConfirm}
      onClose={onClose}
    />
  );
}

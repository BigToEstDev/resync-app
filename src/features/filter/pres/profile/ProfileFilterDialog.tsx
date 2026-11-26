import { useTranslation } from "react-i18next";

import { useAppContainer } from "@/app/AppContainerContext";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { useProcessor } from "@/core/mvi/useProcessor";

import { FilterListView } from "../list/FilterListView";
import { FilterProcessor } from "../list/FilterProcessor";

/**
 * The filter of a profile: the folders inside its pair not synced, on both sides; the folders of the
 * global filter inside the pair - under them, to read. The content - and its processor - exists only
 * while the dialog is open. `onChanged` - the filter was saved changed.
 */
export function ProfileFilterDialog({
  profileId,
  open,
  onClose,
  onChanged,
}: {
  profileId: string;
  open: boolean;
  onClose: () => void;
  onChanged: () => void;
}) {
  const { t } = useTranslation(["filter", "common"]);

  return (
    <Dialog open={open} onOpenChange={(next) => !next && onClose()}>
      {/* No higher than the window: only the folders scroll */}
      <DialogContent className="flex max-h-[calc(100%-2rem)] flex-col sm:max-w-lg">
        <DialogHeader className="shrink-0">
          <DialogTitle>{t("dialog_title")}</DialogTitle>
          <DialogDescription>{t("dialog_description")}</DialogDescription>
        </DialogHeader>
        <ProfileFilterContent profileId={profileId} onChanged={onChanged} />
        <DialogFooter className="shrink-0">
          <DialogClose asChild>
            <Button variant="outline">{t("common:action_close")}</Button>
          </DialogClose>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

function ProfileFilterContent({
  profileId,
  onChanged,
}: {
  profileId: string;
  onChanged: () => void;
}) {
  const { t } = useTranslation("filter");
  const { profileFilter, folderPicker, errorLog } = useAppContainer();
  const [state, processor] = useProcessor(
    () => new FilterProcessor(profileFilter(profileId), folderPicker, errorLog),
    (effect) => {
      if (effect.type === "changed") onChanged();
    },
  );

  return (
    <FilterListView
      state={state}
      processor={processor}
      emptyText={t("empty_profile")}
      inheritedHint={t("inherited_hint")}
      className="flex-1"
    />
  );
}

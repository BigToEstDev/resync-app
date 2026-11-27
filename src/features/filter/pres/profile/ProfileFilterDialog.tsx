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

import { FilterTabs } from "../tabs/FilterTabs";

/**
 * The filter of a profile: what inside its pair is not synced, on both sides - folders, files, masks, each
 * on its tab; what of the global filter acts in the pair - under them, to read. The content - and its processor - exists only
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
      <DialogContent className="sm:max-w-lg">
        <DialogHeader>
          <DialogTitle>{t("dialog_title")}</DialogTitle>
          <DialogDescription>{t("dialog_description")}</DialogDescription>
        </DialogHeader>
        <ProfileFilterContent profileId={profileId} onChanged={onChanged} />
        <DialogFooter>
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
  const { profileFilter } = useAppContainer();
  return (
    <FilterTabs
      scope="profile"
      createFilter={() => profileFilter(profileId)}
      onChanged={onChanged}
      inheritedHint={t("inherited_hint")}
    />
  );
}

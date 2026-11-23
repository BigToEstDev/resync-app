import { Pencil } from "lucide-react";
import { useTranslation } from "react-i18next";

import { ShellIconButton } from "@/components/shell/ShellIconButton";

/**
 * The name of the active profile over its card, with the pencil that opens the dialog of a new name -
 * disabled while a profile is synced (`locked`).
 */
export function ProfileTitle({
  name,
  locked,
  onRename,
}: {
  name: string;
  locked: boolean;
  onRename: () => void;
}) {
  const { t } = useTranslation("profiles");

  return (
    <div className="flex min-w-0 items-center gap-1">
      <h2 className="min-w-0 truncate text-base font-medium" title={name}>
        {name}
      </h2>
      <ShellIconButton
        icon={Pencil}
        label={t("rename_profile")}
        hint={locked ? t("locked_while_sync") : undefined}
        disabled={locked}
        onClick={onRename}
      />
    </div>
  );
}

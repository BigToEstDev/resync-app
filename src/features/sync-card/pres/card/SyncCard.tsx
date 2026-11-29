import { useEffect, type ReactNode } from "react";
import { ArrowDown, ArrowDownUp, RefreshCw } from "lucide-react";
import { useTranslation } from "react-i18next";

import { useAppContainer } from "@/app/AppContainerContext";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { Label } from "@/components/ui/label";
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group";
import { Skeleton } from "@/components/ui/skeleton";
import { useProcessor } from "@/core/mvi/useProcessor";
import { DELETION_MODES, type DeletionMode } from "@/core/sync/Deletion";
import { rulesCount } from "@/features/filter/domain/FilterRules";
import { ProfileFilterDialog } from "@/features/filter/pres/profile/ProfileFilterDialog";
import { useDelayedFlag } from "@/hooks/useDelayedFlag";

import { foldersChosen, type CardFolder } from "../../domain/SyncPair";
import { failureText } from "./failureText";
import { FolderField } from "./FolderField";
import { ConfirmDialog } from "@/components/ui/confirm-dialog";
import { RoundIconButton } from "./RoundIconButton";
import { SyncCardProcessor } from "./SyncCardProcessor";
import type { SyncCardState } from "./SyncCardState";

/** A save quicker than this shows no busy look: the controls do not blink. */
const BUSY_LOOK_DELAY_MS = 300;

/** The names of the modes - the same as in the settings. */
const DELETION_KEYS = {
  permanent: "settings:deletion_permanent",
  trash: "settings:deletion_trash",
  versioning: "settings:deletion_versioning",
} as const satisfies Record<DeletionMode, string>;

const FOLDER_LABELS = {
  source: "source_label",
  destination: "destination_label",
  versions: "versions_label",
} as const satisfies Record<CardFolder, string>;

/**
 * The card of a profile (section 3): the source and the destination one over the other, the direction in
 * the middle between them, the swap on the right; under them - the options of the sync: the differences,
 * where the deleted files go and the versions folder. Made anew for every profile (`key`).
 *
 * `title` - over the folders, the card does not know what (the name of the profile); `onPairChanged` -
 * the folders or the direction were saved changed; `onShowDiffChanged` - whether the differences are
 * shown before the sync, once loaded and on each change; `onTwoWayChanged` - whether it syncs both ways,
 * the same; `onBlockedChanged` - whether the profile may not
 * be scanned or synced now: not loaded, a folder not chosen (the versions folder too, when used), an error
 * shown; `disabled` - nothing of the sync may change now.
 */
export function SyncCard({ title, ...props }: { title?: ReactNode } & CardBodyProps) {
  return (
    <div className="grid gap-3">
      {title}
      <CardBody {...props} />
    </div>
  );
}

interface CardBodyProps {
  profileId: string;
  disabled?: boolean;
  onPairChanged?: () => void;
  onShowDiffChanged?: (showDiff: boolean) => void;
  onTwoWayChanged?: (twoWay: boolean) => void;
  onBlockedChanged?: (blocked: boolean) => void;
}

function CardBody({
  profileId,
  disabled = false,
  onPairChanged,
  onShowDiffChanged,
  onTwoWayChanged,
  onBlockedChanged,
}: CardBodyProps) {
  const { t } = useTranslation(["card", "common", "settings"]);
  const { syncCard, folderPicker, profileChanges, filterChanges, errorLog } = useAppContainer();
  const [state, processor] = useProcessor(
    () =>
      new SyncCardProcessor(
        profileId,
        syncCard,
        folderPicker,
        profileChanges,
        filterChanges,
        errorLog,
      ),
    (effect) => {
      if (effect.type === "pairChanged") onPairChanged?.();
    },
  );
  // The processor ignores clicks while busy at once; the controls look busy only when it lasts
  const busy =
    useDelayedFlag(state.picking !== null || state.saving, BUSY_LOOK_DELAY_MS) || disabled;
  const loaded = state.status === "ready";
  const { showDiff } = state.pair;
  useEffect(() => {
    if (loaded) onShowDiffChanged?.(showDiff);
  }, [loaded, showDiff, onShowDiffChanged]);
  const twoWay = state.pair.direction === "twoWay";
  useEffect(() => {
    if (loaded) onTwoWayChanged?.(twoWay);
  }, [loaded, twoWay, onTwoWayChanged]);
  const blocked = !loaded || state.error !== null || !foldersChosen(state.pair);
  useEffect(() => {
    onBlockedChanged?.(blocked);
  }, [blocked, onBlockedChanged]);

  if (state.status === "loading") return <CardSkeleton />;

  if (state.status === "failed") {
    return (
      <div className="flex flex-col items-start gap-2 text-sm text-destructive">
        {t("load_failed")}
        <Button variant="ghost" size="sm" onClick={() => void processor.load()}>
          {t("common:action_retry")}
        </Button>
      </div>
    );
  }

  const errorOf = (field: CardFolder | null) =>
    state.error && state.error.field === field ? failureText(t, state.error.kind) : null;
  const field = (folder: CardFolder) => (
    <FolderField
      id={`folder-${folder}`}
      label={t(FOLDER_LABELS[folder])}
      path={state.pair[folder]}
      placeholder={t("folder_placeholder")}
      error={errorOf(folder)}
      busy={state.picking === folder}
      disabled={busy}
      onPick={() => void processor.pickFolder(folder)}
    />
  );

  return (
    <div className="grid gap-2">
      {field("source")}
      <Between state={state} busy={busy} processor={processor} />
      {field("destination")}
      {errorOf(null) && <p className="text-sm text-destructive">{errorOf(null)}</p>}
      <div className="flex items-center gap-2 pt-4">
        <Checkbox
          id={`show-diff-${profileId}`}
          checked={showDiff}
          disabled={busy}
          onCheckedChange={() => void processor.toggleShowDiff()}
        />
        <Label htmlFor={`show-diff-${profileId}`} className="text-sm font-normal">
          {t("show_diff_label")}
        </Label>
      </div>
      <div className="grid gap-2 pt-4">
        <span className="text-xs tracking-widest text-muted-foreground uppercase">
          {t("deletion_label")}
        </span>
        <RadioGroup
          value={state.pair.deletion}
          aria-label={t("deletion_label")}
          disabled={busy}
          className="gap-2"
          onValueChange={(mode) => void processor.setDeletion(mode as DeletionMode)}
        >
          {DELETION_MODES.map((mode) => (
            <div key={mode} className="flex items-center gap-2">
              <RadioGroupItem id={`deletion-${profileId}-${mode}`} value={mode} />
              <Label htmlFor={`deletion-${profileId}-${mode}`} className="text-sm font-normal">
                {t(DELETION_KEYS[mode])}
              </Label>
            </div>
          ))}
        </RadioGroup>
      </div>
      {/* The versions folder only with its mode, sliding in */}
      {state.pair.deletion === "versioning" && (
        <div className="animate-in duration-200 fade-in slide-in-from-top-2">
          {field("versions")}
        </div>
      )}
      <FilterRow
        count={rulesCount(state.pair.filter)}
        disabled={busy}
        onEdit={() => processor.openFilter()}
      />
      <ProfileFilterDialog
        profileId={profileId}
        open={state.editingFilter}
        onClose={() => processor.closeFilter()}
        onChanged={() => void processor.filterChanged()}
      />
      <ConfirmDialog
        open={state.confirmingNoDiff}
        title={t("no_diff_title")}
        description={t("no_diff_description")}
        onConfirm={() => void processor.confirmNoDiff()}
        onClose={() => processor.cancelNoDiff()}
      />
      <ConfirmDialog
        open={state.confirmingPermanent}
        title={t("settings:permanent_title")}
        description={t("settings:permanent_description")}
        onConfirm={() => void processor.confirmPermanent()}
        onClose={() => processor.cancelPermanent()}
      />
    </div>
  );
}

/** The filter of the profile: how many rules it has - folders, files, masks; «Edit» opens it. */
function FilterRow({
  count,
  disabled,
  onEdit,
}: {
  count: number;
  disabled: boolean;
  onEdit: () => void;
}) {
  const { t } = useTranslation(["card", "common"]);

  return (
    <div className="grid gap-2 pt-4">
      <span className="text-xs tracking-widest text-muted-foreground uppercase">
        {t("filter_label")}
      </span>
      <div className="flex items-center justify-between gap-3">
        <span className="text-sm text-muted-foreground">
          {count === 0 ? t("filter_none") : t("filter_count", { count })}
        </span>
        <Button variant="outline" size="sm" disabled={disabled} onClick={onEdit}>
          {t("common:action_edit")}
        </Button>
      </div>
    </div>
  );
}

function Between({
  state,
  busy,
  processor,
}: {
  state: SyncCardState;
  busy: boolean;
  processor: SyncCardProcessor;
}) {
  const { t } = useTranslation("card");
  const oneWay = state.pair.direction === "oneWay";

  return (
    <div className="relative flex items-center justify-center">
      <RoundIconButton
        look="ring"
        icon={oneWay ? ArrowDown : ArrowDownUp}
        label={t(oneWay ? "direction_one_way" : "direction_two_way")}
        disabled={busy}
        onClick={() => void processor.toggleDirection()}
      />
      <RoundIconButton
        look="small"
        icon={RefreshCw}
        label={t("swap")}
        disabled={busy}
        onClick={() => void processor.swap()}
        className="absolute right-2"
      />
    </div>
  );
}

function CardSkeleton() {
  return (
    <div className="grid gap-2" aria-busy>
      <Skeleton className="h-3 w-20" />
      <Skeleton className="h-11 w-full rounded-lg" />
      <Skeleton className="mx-auto size-11 rounded-full" />
      <Skeleton className="h-3 w-24" />
      <Skeleton className="h-11 w-full rounded-lg" />
    </div>
  );
}

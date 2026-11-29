import { useRef, type ReactNode } from "react";
import { Plus } from "lucide-react";
import { useTranslation } from "react-i18next";

import { useAppContainer } from "@/app/AppContainerContext";
import { ShellIconButton } from "@/components/shell/ShellIconButton";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { useProcessor } from "@/core/mvi/useProcessor";
import { useHorizontalWheel } from "@/hooks/useHorizontalWheel";

import { PROFILES_MAX, type Profile } from "../../domain/Profile";
import { DeleteDialog } from "../shared/DeleteDialog";
import { NameDialog } from "../shared/NameDialog";
import { TabsLayout } from "../shared/TabsLayout";
import { ProfilesProcessor } from "./ProfilesProcessor";
import type { ProfilesState } from "./ProfilesState";
import { ProfileTab } from "./ProfileTab";
import { ProfileTitle } from "./ProfileTitle";
import { TabsDnd } from "./TabsDnd";

/**
 * The tabs of the profiles of the preset `presetId` (section 2), after its `presetSwitcher`, and, under
 * them, what the active profile shows - `children`, with its `title`: the name and the pencil of renaming
 * it, for the card. Shown always: no profile yet (none, or still loading) - `null`, and the sections under
 * the tabs are empty. Made anew for every preset (`key`).
 */
export function ProfilesScreen({
  presetId,
  presetSwitcher,
  children,
}: {
  presetId: string;
  presetSwitcher: ReactNode;
  children: (profile: Profile | null, title: ReactNode) => ReactNode;
}) {
  const { t } = useTranslation(["profiles", "common"]);
  const { profiles, syncActivity, errorLog } = useAppContainer();
  const [state, processor] = useProcessor(
    () => new ProfilesProcessor(presetId, profiles, syncActivity, errorLog),
  );
  const active = state.profiles.find((p) => p.id === state.activeId) ?? null;
  const title = active && (
    <ProfileTitle
      name={active.name}
      locked={state.locked}
      onRename={() => processor.openRename(active)}
    />
  );

  return (
    <>
      <TabsLayout
        bar={
          <>
            {presetSwitcher}
            <Tabs state={state} processor={processor} />
            <NewProfileButton
              canCreate={processor.canCreate()}
              limitReached={state.profiles.length >= PROFILES_MAX}
              locked={state.locked}
              empty={state.status === "ready" && state.profiles.length === 0}
              onClick={() => processor.openCreate()}
            />
          </>
        }
      >
        {children(active, title)}
      </TabsLayout>

      <NameDialog
        dialog={state.create}
        subject="profile"
        title={t("new_profile")}
        placeholder={t("name_placeholder")}
        submitLabel={t("common:action_create")}
        onNameChange={(name) => processor.changeName(name)}
        onSubmit={() => void processor.submitCreate()}
        onClose={() => processor.closeCreate()}
      />
      <NameDialog
        dialog={state.rename}
        subject="profile"
        title={t("rename_profile")}
        placeholder={t("name_placeholder")}
        submitLabel={t("common:action_save")}
        onNameChange={(name) => processor.changeRenameName(name)}
        onSubmit={() => void processor.submitRename()}
        onClose={() => processor.closeRename()}
      />
      <DeleteDialog
        dialog={state.remove}
        subject="profile"
        title={t("delete_title", { name: state.remove?.profile.name ?? "" })}
        description={t("delete_description")}
        onConfirm={() => void processor.confirmDelete()}
        onClose={() => processor.closeDelete()}
      />
    </>
  );
}

function Tabs({ state, processor }: { state: ProfilesState; processor: ProfilesProcessor }) {
  const { t } = useTranslation(["profiles", "common"]);

  if (state.status === "loading") {
    return (
      <div className="flex flex-1 items-center gap-1" aria-busy>
        <Skeleton className="h-7 w-32 rounded-(--radius-tab)" />
        <Skeleton className="h-7 w-24 rounded-(--radius-tab)" />
      </div>
    );
  }

  if (state.status === "failed") {
    return (
      <div className="flex flex-1 items-center gap-2 px-2 text-sm text-destructive">
        {t("tabs_load_failed")}
        <Button variant="ghost" size="sm" onClick={() => void processor.load()}>
          {t("common:action_retry")}
        </Button>
      </div>
    );
  }

  return (
    <TabsDnd
      profiles={state.profiles}
      onMove={(id, targetId) => void processor.moveTo(id, targetId)}
    >
      <TabStrip>
        {state.profiles.map((profile, index) => (
          <ProfileTab
            key={profile.id}
            profile={profile}
            index={index}
            active={profile.id === state.activeId}
            locked={state.locked}
            onSelect={() => processor.select(profile.id)}
            onDelete={() => processor.askDelete(profile)}
            onMoveBy={(step) => void processor.moveBy(profile.id, step)}
          />
        ))}
      </TabStrip>
    </TabsDnd>
  );
}

/** The row of the tabs: scrolls sideways by the wheel, with no scrollbar. */
function TabStrip({ children }: { children: ReactNode }) {
  const ref = useRef<HTMLDivElement>(null);
  useHorizontalWheel(ref);

  return (
    <div
      ref={ref}
      role="tablist"
      className="scrollbar-none flex flex-1 items-center gap-1 overflow-x-auto"
    >
      {children}
    </div>
  );
}

/**
 * The button of a new profile. `empty` - the preset has no profile yet (the first run, a new preset): it is
 * the only thing to do, so the button is in the primary color, with a halo pulsing behind it - not
 * pulsing when the system asks for reduced motion.
 */
function NewProfileButton({
  canCreate,
  limitReached,
  locked,
  empty,
  onClick,
}: {
  canCreate: boolean;
  limitReached: boolean;
  locked: boolean;
  empty: boolean;
  onClick: () => void;
}) {
  const { t } = useTranslation("profiles");
  const hint = locked
    ? t("locked_while_sync")
    : limitReached
      ? t("error_limit_reached", { max: PROFILES_MAX })
      : undefined;

  const button = (
    <ShellIconButton
      icon={Plus}
      label={t("new_profile")}
      hint={hint}
      tooltipSide="bottom"
      disabled={!canCreate}
      onClick={onClick}
      {...(empty && { variant: "default", className: "relative" })}
    />
  );
  if (!empty) return button;

  return (
    <span className="relative inline-flex">
      <span
        aria-hidden
        className="pointer-events-none absolute inset-0 rounded-[min(var(--radius-md),12px)] bg-primary/40 motion-safe:animate-ping"
      />
      {button}
    </span>
  );
}

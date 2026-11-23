import { useRef, type ReactNode } from "react";
import { Plus } from "lucide-react";
import { useTranslation } from "react-i18next";

import { useAppContainer } from "@/app/AppContainerContext";
import { Section } from "@/components/shell/Section";
import { ShellIconButton } from "@/components/shell/ShellIconButton";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { useProcessor } from "@/core/mvi/useProcessor";
import { useHorizontalWheel } from "@/hooks/useHorizontalWheel";

import { PROFILES_MAX, type Profile } from "../../domain/Profile";
import { DeleteProfileDialog } from "./DeleteProfileDialog";
import { ProfileNameDialog } from "./ProfileNameDialog";
import { ProfilesProcessor } from "./ProfilesProcessor";
import type { ProfilesState } from "./ProfilesState";
import { ProfileTab } from "./ProfileTab";
import { ProfileTitle } from "./ProfileTitle";
import { TabsDnd } from "./TabsDnd";

/**
 * The tabs of the profiles (section 2) and, under them, what the active profile shows - `children`, with
 * its `title`: the name and the pencil of renaming it, for the card. Shown always: no profile yet (none,
 * or still loading) - `null`, and the sections under the tabs are empty.
 */
export function ProfilesScreen({
  children,
}: {
  children: (profile: Profile | null, title: ReactNode) => ReactNode;
}) {
  const { t } = useTranslation(["profiles", "common"]);
  const { profiles, syncActivity, errorLog } = useAppContainer();
  const [state, processor] = useProcessor(
    () => new ProfilesProcessor(profiles, syncActivity, errorLog),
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
    <div className="flex h-full flex-col gap-shell">
      <Section className="flex h-9 shrink-0 items-center gap-1 rounded-(--radius-section-top) p-1">
        <Tabs state={state} processor={processor} />
        <NewProfileButton
          canCreate={processor.canCreate()}
          limitReached={state.profiles.length >= PROFILES_MAX}
          locked={state.locked}
          onClick={() => processor.openCreate()}
        />
      </Section>

      <div className="min-h-0 flex-1">{children(active, title)}</div>

      <ProfileNameDialog
        dialog={state.create}
        title={t("new_profile")}
        submitLabel={t("common:action_create")}
        onNameChange={(name) => processor.changeName(name)}
        onSubmit={() => void processor.submitCreate()}
        onClose={() => processor.closeCreate()}
      />
      <ProfileNameDialog
        dialog={state.rename}
        title={t("rename_profile")}
        submitLabel={t("common:action_save")}
        onNameChange={(name) => processor.changeRenameName(name)}
        onSubmit={() => void processor.submitRename()}
        onClose={() => processor.closeRename()}
      />
      <DeleteProfileDialog
        dialog={state.remove}
        onConfirm={() => void processor.confirmDelete()}
        onClose={() => processor.closeDelete()}
      />
    </div>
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

function NewProfileButton({
  canCreate,
  limitReached,
  locked,
  onClick,
}: {
  canCreate: boolean;
  limitReached: boolean;
  locked: boolean;
  onClick: () => void;
}) {
  const { t } = useTranslation("profiles");
  const hint = locked
    ? t("locked_while_sync")
    : limitReached
      ? t("error_limit_reached", { max: PROFILES_MAX })
      : undefined;

  return (
    <ShellIconButton
      icon={Plus}
      label={t("new_profile")}
      hint={hint}
      tooltipSide="bottom"
      disabled={!canCreate}
      onClick={onClick}
    />
  );
}

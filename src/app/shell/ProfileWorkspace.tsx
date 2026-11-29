import { useCallback, type ReactNode } from "react";

import { useAppContainer } from "@/app/AppContainerContext";
import { useProcessor } from "@/core/mvi/useProcessor";
import { DiffButton } from "@/features/diff/pres/diff/DiffButton";
import { DiffPanel } from "@/features/diff/pres/diff/DiffPanel";
import { DiffProcessor } from "@/features/diff/pres/diff/DiffProcessor";
import { SyncCard } from "@/features/sync-card/pres/card/SyncCard";

import { Workspace } from "./Workspace";

/**
 * The workspace of one profile: its card with the button of the diff on the left, the diff on the right.
 * Both share one diff; a change of the folders in the card forgets it, a change of whether the
 * differences are shown does not; an error in the card keeps the diff from being built or synced; the
 * card waits while the diff is built or synced. Made anew for every
 * profile (`key`).
 *
 * `title` - over the card: the name of the profile, from the tabs.
 */
export function ProfileWorkspace({ profileId, title }: { profileId: string; title: ReactNode }) {
  const { diff, sync, diffViews, syncActivity, filterChanges, errorLog } = useAppContainer();
  const [state, processor] = useProcessor(
    () =>
      new DiffProcessor(profileId, diff, sync, diffViews, syncActivity, filterChanges, errorLog),
  );
  const setShowDiff = useCallback(
    (showDiff: boolean) => processor.setShowDiff(showDiff),
    [processor],
  );
  const setTwoWay = useCallback((twoWay: boolean) => processor.setTwoWay(twoWay), [processor]);
  const setBlocked = useCallback((blocked: boolean) => processor.setBlocked(blocked), [processor]);

  return (
    <Workspace
      card={
        <SyncCard
          title={title}
          profileId={profileId}
          // What is scanned or synced stays as it is
          disabled={state.status.type === "building" || state.status.type === "syncing"}
          onPairChanged={() => void processor.reset()}
          onShowDiffChanged={setShowDiff}
          onTwoWayChanged={setTwoWay}
          onBlockedChanged={setBlocked}
        />
      }
      cardActions={<DiffButton state={state} processor={processor} />}
      tree={<DiffPanel state={state} processor={processor} />}
    />
  );
}

import { useAppContainer } from "@/app/AppContainerContext";
import { useProcessor } from "@/core/mvi/useProcessor";
import { DiffButton } from "@/features/diff/pres/diff/DiffButton";
import { DiffPanel } from "@/features/diff/pres/diff/DiffPanel";
import { DiffProcessor } from "@/features/diff/pres/diff/DiffProcessor";
import { SyncCard } from "@/features/sync-card/pres/card/SyncCard";

import { Workspace } from "./Workspace";

/**
 * The workspace of one profile: its card with the button of the diff on the left, the diff on the right.
 * Both share one diff; a change of the folders in the card forgets it. Made anew for every profile (`key`).
 */
export function ProfileWorkspace({ profileId }: { profileId: string }) {
  const { diff, diffViews, errorLog } = useAppContainer();
  const [state, processor] = useProcessor(
    () => new DiffProcessor(profileId, diff, diffViews, errorLog),
  );

  return (
    <Workspace
      card={
        <div className="grid gap-4">
          <SyncCard profileId={profileId} onPairChanged={() => void processor.reset()} />
          <DiffButton state={state} processor={processor} />
        </div>
      }
      tree={<DiffPanel state={state} processor={processor} />}
    />
  );
}

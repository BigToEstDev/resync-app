import { createFileRoute } from "@tanstack/react-router";

import { Workspace } from "@/app/shell/Workspace";
import { ProfilesScreen } from "@/features/profiles/pres/tabs/ProfilesScreen";
import { SyncCard } from "@/features/sync-card/pres/card/SyncCard";

// The start of the app: the tabs of the profiles, the card and the tree of the active one - empty while
// there is none
export const Route = createFileRoute("/")({
  component: Start,
});

function Start() {
  return (
    <ProfilesScreen>
      {(profile) => (
        <Workspace card={profile && <SyncCard key={profile.id} profileId={profile.id} />} />
      )}
    </ProfilesScreen>
  );
}

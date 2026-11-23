import { createFileRoute } from "@tanstack/react-router";

import { ProfileWorkspace } from "@/app/shell/ProfileWorkspace";
import { Workspace } from "@/app/shell/Workspace";
import { ProfilesScreen } from "@/features/profiles/pres/tabs/ProfilesScreen";

// The start of the app: the tabs of the profiles, the card and the tree of the active one - empty while
// there is none
export const Route = createFileRoute("/")({
  component: Start,
});

function Start() {
  return (
    <ProfilesScreen>
      {(profile, title) =>
        profile ? (
          <ProfileWorkspace key={profile.id} profileId={profile.id} title={title} />
        ) : (
          <Workspace />
        )
      }
    </ProfilesScreen>
  );
}

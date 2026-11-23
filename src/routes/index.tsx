import { createFileRoute } from "@tanstack/react-router";

import { ProfileWorkspace } from "@/app/shell/ProfileWorkspace";
import { Workspace } from "@/app/shell/Workspace";
import { PresetsScreen } from "@/features/profiles/pres/presets/PresetsScreen";
import { ProfilesScreen } from "@/features/profiles/pres/tabs/ProfilesScreen";

// The start of the app: the active preset with its tabs, the card and the tree of the active profile -
// empty while there is none
export const Route = createFileRoute("/")({
  component: Start,
});

function Start() {
  return (
    <PresetsScreen empty={<Workspace />}>
      {(presetId, switcher) => (
        <ProfilesScreen key={presetId} presetId={presetId} presetSwitcher={switcher}>
          {(profile, title) =>
            profile ? (
              <ProfileWorkspace key={profile.id} profileId={profile.id} title={title} />
            ) : (
              <Workspace />
            )
          }
        </ProfilesScreen>
      )}
    </PresetsScreen>
  );
}

/**
 * A sync profile: one tab of the app, in its preset. The folders and the settings come with the sync
 * card.
 */
export interface Profile {
  id: string;
  presetId: string;
  name: string;
  /** RFC 3339; the tabs are in this order. */
  createdAt: string;
}

// The same limits as in resync-core (`profile::MAX_NAME_CHARS`, `profile::MAX_PROFILES`): the UI keeps the
// user inside them, the core refuses anything outside them. The limit of the profiles is per preset
export const PROFILE_NAME_MAX = 64;
export const PROFILES_MAX = 16;

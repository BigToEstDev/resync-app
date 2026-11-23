/**
 * A preset: a set of profiles - tabs - the app switches between. Its name follows the rules of a
 * profile's (`PROFILE_NAME_MAX`, unique regardless of the case).
 */
export interface Preset {
  id: string;
  name: string;
  /** RFC 3339; the presets are listed in this order. */
  createdAt: string;
}

// The same limit as in resync-core (`profile::MAX_PRESETS`)
export const PRESETS_MAX = 12;

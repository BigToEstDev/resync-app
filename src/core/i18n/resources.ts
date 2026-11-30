import enAbout from "./locales/en/about.json";
import enCard from "./locales/en/card.json";
import enCommon from "./locales/en/common.json";
import enDiff from "./locales/en/diff.json";
import enFilter from "./locales/en/filter.json";
import enProfiles from "./locales/en/profiles.json";
import enSettings from "./locales/en/settings.json";
import enShell from "./locales/en/shell.json";
import ruAbout from "./locales/ru/about.json";
import ruCard from "./locales/ru/card.json";
import ruCommon from "./locales/ru/common.json";
import ruDiff from "./locales/ru/diff.json";
import ruFilter from "./locales/ru/filter.json";
import ruProfiles from "./locales/ru/profiles.json";
import ruSettings from "./locales/ru/settings.json";
import ruShell from "./locales/ru/shell.json";

/**
 * The strings of the UI: `locales/<language>/<namespace>.json`.
 *
 * - `common` - what every screen shares: `action_*` (OK, Cancel, Save...), `error_*`, `app_name`.
 *   A screen uses these instead of its own copy; its own string only when the text on it differs.
 * - A feature adds its own namespace (`locales/<language>/<feature>.json`), registered here for every
 *   language. Keys: `snake_case`, prefixed by the screen inside the namespace (`compare_title`).
 * - English is the reference: the keys are typed from it (`i18next.d.ts`), and `locales.test.ts` checks
 *   that every other language has exactly its keys.
 */
export const resources = {
  en: {
    common: enCommon,
    shell: enShell,
    profiles: enProfiles,
    card: enCard,
    diff: enDiff,
    filter: enFilter,
    settings: enSettings,
    about: enAbout,
  },
  ru: {
    common: ruCommon,
    shell: ruShell,
    profiles: ruProfiles,
    card: ruCard,
    diff: ruDiff,
    filter: ruFilter,
    settings: ruSettings,
    about: ruAbout,
  },
} as const;

export type Language = keyof typeof resources;

/** The languages the app has, in the order of the list in the settings. */
export const LANGUAGES = Object.keys(resources) as Language[];

export const defaultNS = "common";

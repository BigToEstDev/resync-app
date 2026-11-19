import i18n from "i18next";
import { initReactI18next } from "react-i18next";

import enCommon from "./locales/en/common.json";
import ruCommon from "./locales/ru/common.json";

// Strings of the ui, one namespace per area: `common` holds what every screen shares - the `action_*`
// strings. A feature adds its own namespace next to it.
export const resources = {
  en: { common: enCommon },
  ru: { common: ruCommon },
} as const;

export const defaultNS = "common";

export type Language = keyof typeof resources;

// The language of the system until the app has its own setting
function systemLanguage(): Language {
  return navigator.language.toLowerCase().startsWith("ru") ? "ru" : "en";
}

void i18n.use(initReactI18next).init({
  resources,
  lng: systemLanguage(),
  fallbackLng: "en",
  defaultNS,
  ns: Object.keys(resources.en),
  // React escapes on its own
  interpolation: { escapeValue: false },
});

export default i18n;

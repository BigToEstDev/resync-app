import i18n from "i18next";
import { initReactI18next } from "react-i18next";

import { defaultNS, LANGUAGES, resources, type Language } from "./resources";

/** The language of the UI: one of `LANGUAGES`, or the system's. */
export type LanguageChoice = Language | "system";

// The system's language if the app has it, English otherwise
function systemLanguage(): Language {
  const system = navigator.language.toLowerCase();
  return LANGUAGES.find((language) => system.startsWith(language)) ?? "en";
}

function resolve(choice: LanguageChoice): Language {
  return choice === "system" ? systemLanguage() : choice;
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

/** Switches the UI to the chosen language; `<html lang>` follows it. */
export async function setLanguage(choice: LanguageChoice): Promise<void> {
  const language = resolve(choice);
  await i18n.changeLanguage(language);
  document.documentElement.lang = language;
}

export default i18n;

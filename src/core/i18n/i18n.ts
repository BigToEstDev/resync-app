import i18n from "i18next";
import { initReactI18next } from "react-i18next";

import { defaultNS, resources, type Language } from "./resources";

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

import "i18next";

import type { defaultNS, resources } from "./i18n";

// Typed keys: `t("action_save")` compiles, a key missing from the English file does not
declare module "i18next" {
  interface CustomTypeOptions {
    defaultNS: typeof defaultNS;
    resources: (typeof resources)["en"];
  }
}

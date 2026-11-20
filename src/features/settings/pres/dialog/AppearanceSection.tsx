import { Monitor, Moon, Sun, type LucideIcon } from "lucide-react";
import { useTranslation } from "react-i18next";

import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import type { LanguageChoice } from "@/core/i18n/i18n";
import { LANGUAGES } from "@/core/i18n/resources";
import type { ThemeMode } from "@/core/theme/theme";

import type { AppSettings } from "../../domain/AppSettings";
import { SettingCard } from "./SettingCard";

const THEMES: {
  mode: ThemeMode;
  icon: LucideIcon;
  label: "option_system" | "theme_light" | "theme_dark";
}[] = [
  { mode: "system", icon: Monitor, label: "option_system" },
  { mode: "light", icon: Sun, label: "theme_light" },
  { mode: "dark", icon: Moon, label: "theme_dark" },
];

/** The look of the app: the theme and the language of the UI. */
export function AppearanceSection({
  settings,
  onChange,
}: {
  settings: AppSettings;
  onChange: (patch: Partial<AppSettings>) => void;
}) {
  const { t } = useTranslation("settings");

  return (
    <div className="grid gap-3">
      <SettingCard title={t("theme_title")} description={t("theme_description")}>
        <ToggleGroup
          type="single"
          variant="outline"
          value={settings.theme}
          aria-label={t("theme_title")}
          // Clicking the chosen one again would clear the choice - a theme is always chosen
          onValueChange={(value) => value && onChange({ theme: value as ThemeMode })}
        >
          {THEMES.map(({ mode, icon: Icon, label }) => (
            <ToggleGroupItem key={mode} value={mode}>
              <Icon />
              {t(label)}
            </ToggleGroupItem>
          ))}
        </ToggleGroup>
      </SettingCard>

      <SettingCard title={t("language_title")} description={t("language_description")}>
        <Select
          value={settings.language}
          onValueChange={(value) => onChange({ language: value as LanguageChoice })}
        >
          <SelectTrigger className="w-44" aria-label={t("language_title")}>
            <SelectValue />
          </SelectTrigger>
          <SelectContent position="popper">
            <SelectItem value="system">{t("option_system")}</SelectItem>
            {LANGUAGES.map((language) => (
              <SelectItem key={language} value={language}>
                {t(`language_${language}`)}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      </SettingCard>
    </div>
  );
}

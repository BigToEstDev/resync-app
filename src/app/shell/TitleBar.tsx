import { useState } from "react";
import { Menu, Settings } from "lucide-react";
import { useTranslation } from "react-i18next";

import { useAppContainer } from "@/app/AppContainerContext";
import { ShellIconButton } from "@/components/shell/ShellIconButton";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { SettingsDialog } from "@/features/settings/pres/dialog/SettingsDialog";
import { cn } from "@/lib/utils";

import { WindowControls } from "./WindowControls";

/**
 * The app's own title bar (section 0): the menu, the name, a drag area and the window buttons.
 *
 * `data-tauri-drag-region` drags the window and maximizes it on a double click; it works only on the
 * element itself, so the name carries it too. On macOS the system buttons sit on the left over the bar.
 */
export function TitleBar() {
  const { t } = useTranslation(["shell", "settings", "common"]);
  const { window } = useAppContainer();
  const macos = window.platform === "macos";
  const [settingsOpen, setSettingsOpen] = useState(false);

  return (
    <header
      data-tauri-drag-region
      className={cn("flex h-10 shrink-0 items-center gap-2 px-shell select-none", macos && "pl-20")}
    >
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <ShellIconButton icon={Menu} label={t("title_menu")} />
        </DropdownMenuTrigger>
        <DropdownMenuContent className="min-w-48">
          <DropdownMenuItem onSelect={() => setSettingsOpen(true)}>
            <Settings />
            {t("settings:title")}
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
      <SettingsDialog open={settingsOpen} onOpenChange={setSettingsOpen} />

      <span data-tauri-drag-region className="flex-1 text-sm text-muted-foreground">
        {t("common:app_name")}
      </span>

      {!macos && <WindowControls />}
    </header>
  );
}

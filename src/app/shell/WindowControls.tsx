import { Copy, Minus, Square, X } from "lucide-react";
import { useTranslation } from "react-i18next";

import { useAppContainer } from "@/app/AppContainerContext";
import { ShellIconButton } from "@/components/shell/ShellIconButton";

import { useWindowMaximized } from "./useWindowMaximized";

/** Minimize, maximize / restore and close - for Windows and Linux; macOS keeps its own buttons. */
export function WindowControls() {
  const { t } = useTranslation(["shell", "common"]);
  const { window, errorLog } = useAppContainer();
  const maximized = useWindowMaximized();

  const run = (where: string, action: () => Promise<void>) => () =>
    void action().catch((error: unknown) => errorLog.unexpected(where, error));

  return (
    <div className="flex items-center gap-1 text-muted-foreground">
      <ShellIconButton
        icon={Minus}
        label={t("window_minimize")}
        onClick={run("window.minimize", () => window.minimize())}
      />
      <ShellIconButton
        icon={maximized ? Copy : Square}
        label={maximized ? t("window_restore") : t("window_maximize")}
        onClick={run("window.toggleMaximize", () => window.toggleMaximize())}
      />
      <ShellIconButton
        icon={X}
        label={t("common:action_close")}
        onClick={run("window.close", () => window.close())}
        className="hover:bg-destructive hover:text-destructive-foreground dark:hover:bg-destructive"
      />
    </div>
  );
}

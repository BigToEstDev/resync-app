import React from "react";
import ReactDOM from "react-dom/client";
import { RouterProvider } from "@tanstack/react-router";

import { AppContainerProvider } from "@/app/AppContainerContext";
import { createAppContainer } from "@/app/container";
import { createAppRouter } from "@/app/router";
import "@/core/i18n/i18n";
import { installTheme } from "@/core/theme/theme";
import { installNoContextMenu } from "@/core/window/contextMenu";
import { applySavedSettings } from "@/features/settings/pres/applySettings";
import "./index.css";

installTheme();
installNoContextMenu();

const container = createAppContainer();
const router = createAppRouter(container);

// The saved theme and language first: the window never shows the defaults for a moment
void applySavedSettings(container.settings, container.errorLog).then(() => {
  ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
    <React.StrictMode>
      <AppContainerProvider container={container}>
        <RouterProvider router={router} />
      </AppContainerProvider>
    </React.StrictMode>,
  );
});

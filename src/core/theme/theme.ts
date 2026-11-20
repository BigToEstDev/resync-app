import { createStore } from "zustand/vanilla";

/**
 * Light, dark or by the system; dark until the user chooses. The choice is kept in the settings
 * (`features/settings`), which set it here at the start and on a change.
 */
export type ThemeMode = "system" | "light" | "dark";

export const DEFAULT_THEME_MODE: ThemeMode = "dark";

export const themeStore = createStore<{ mode: ThemeMode }>()(() => ({ mode: DEFAULT_THEME_MODE }));

export function setThemeMode(mode: ThemeMode): void {
  themeStore.setState({ mode });
}

const darkQuery = "(prefers-color-scheme: dark)";

function apply(mode: ThemeMode): void {
  const dark = mode === "dark" || (mode === "system" && window.matchMedia(darkQuery).matches);
  document.documentElement.classList.toggle("dark", dark);
}

/** Puts the theme on the page and keeps it there - on a change of the mode and of the system's theme. */
export function installTheme(): void {
  apply(themeStore.getState().mode);
  themeStore.subscribe(({ mode }) => apply(mode));
  window.matchMedia(darkQuery).addEventListener("change", () => apply(themeStore.getState().mode));
}

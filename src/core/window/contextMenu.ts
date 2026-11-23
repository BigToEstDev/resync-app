/**
 * Turns off the webview's own context menu ("Reload", "Save as", "Inspect"...) everywhere - in the
 * text fields and in dev too: copy and paste go by the keyboard. A screen that needs a menu of its
 * own opens it from its element's handler; this one only stops the default.
 */
export function installNoContextMenu(): void {
  document.addEventListener("contextmenu", (event) => event.preventDefault());
}

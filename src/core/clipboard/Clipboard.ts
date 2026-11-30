/** The clipboard of the system: text put into it. An interface so that processors stay testable. */
export interface Clipboard {
  copy(text: string): Promise<void>;
}

/** The clipboard of the webview - no plugin needed for writing text. */
export class NavigatorClipboard implements Clipboard {
  copy(text: string): Promise<void> {
    return navigator.clipboard.writeText(text);
  }
}

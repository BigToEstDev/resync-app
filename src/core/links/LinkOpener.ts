/** Opens a web page in the browser of the system. An interface so that processors stay testable. */
export interface LinkOpener {
  open(url: string): Promise<void>;
}

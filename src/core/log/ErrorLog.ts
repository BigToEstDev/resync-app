/**
 * Where failures nobody expected go: the "something went wrong" case of a screen, with its cause.
 *
 * An interface so that processors stay testable without a console. Devtools - and with them the console -
 * exist in debug builds only.
 */
export interface ErrorLog {
  unexpected(where: string, error: unknown): void;
}

export class ConsoleErrorLog implements ErrorLog {
  unexpected(where: string, error: unknown): void {
    console.error(`[${where}] unexpected failure`, error);
  }
}

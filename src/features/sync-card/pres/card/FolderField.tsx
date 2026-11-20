import { LoaderCircle } from "lucide-react";

import { cn } from "@/lib/utils";

/**
 * A folder of the card: a label over a field that is a button, not an input - a click opens the folder
 * dialog. The path is cut at the end, the whole of it is in the tooltip.
 */
export function FolderField({
  id,
  label,
  path,
  placeholder,
  error,
  busy,
  disabled,
  onPick,
}: {
  id: string;
  label: string;
  path: string | null;
  placeholder: string;
  error: string | null;
  /** The folder dialog of this field is open. */
  busy: boolean;
  disabled: boolean;
  onPick: () => void;
}) {
  const labelId = `${id}-label`;
  const errorId = `${id}-error`;

  return (
    <div className="grid gap-1.5">
      <span id={labelId} className="text-xs tracking-widest text-muted-foreground uppercase">
        {label}
      </span>
      <button
        type="button"
        aria-labelledby={labelId}
        aria-describedby={error ? errorId : undefined}
        aria-invalid={error !== null}
        aria-busy={busy}
        title={path ?? undefined}
        disabled={disabled}
        onClick={onPick}
        className={cn(
          "flex h-11 w-full items-center gap-2 rounded-lg border border-transparent bg-muted px-3 text-left text-sm transition-colors outline-none",
          "hover:border-border focus-visible:ring-2 focus-visible:ring-ring/50 disabled:cursor-default",
          "aria-invalid:border-destructive",
        )}
      >
        <span className={cn("min-w-0 flex-1 truncate", !path && "text-muted-foreground")}>
          {path ?? placeholder}
        </span>
        {busy && <LoaderCircle className="size-4 shrink-0 animate-spin text-muted-foreground" />}
      </button>
      {error && (
        <p id={errorId} className="text-sm text-destructive">
          {error}
        </p>
      )}
    </div>
  );
}

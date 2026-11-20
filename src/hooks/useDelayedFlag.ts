import { useEffect, useState } from "react";

/**
 * `flag`, but turned on only after it has stayed on for `delayMs`; turned off at once. For a busy look
 * that a quick operation never shows - no blink of the controls on a save that takes a moment.
 */
export function useDelayedFlag(flag: boolean, delayMs: number): boolean {
  const [delayed, setDelayed] = useState(false);

  useEffect(() => {
    if (!flag) return;
    const timer = setTimeout(() => setDelayed(true), delayMs);
    // The next time the flag goes on, the delay starts over
    return () => {
      clearTimeout(timer);
      setDelayed(false);
    };
  }, [flag, delayMs]);

  return flag && delayed;
}

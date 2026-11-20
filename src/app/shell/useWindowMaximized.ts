import { useEffect, useState } from "react";

import { useAppContainer } from "@/app/AppContainerContext";

/** Whether the window is maximized now - for the icon of the maximize / restore button. */
export function useWindowMaximized(): boolean {
  const { window, errorLog } = useAppContainer();
  const [maximized, setMaximized] = useState(false);

  useEffect(() => {
    let active = true;
    const refresh = () =>
      window
        .isMaximized()
        .then((value) => active && setMaximized(value))
        .catch((error: unknown) => errorLog.unexpected("window.isMaximized", error));

    void refresh();
    const unsubscribe = window.onResized(() => void refresh());
    return () => {
      active = false;
      void unsubscribe.then((stop) => stop());
    };
  }, [window, errorLog]);

  return maximized;
}

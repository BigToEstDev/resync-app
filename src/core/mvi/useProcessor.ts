import { useEffect, useRef, useState } from "react";
import { useStore } from "zustand";

import type { Processor } from "@/core/mvi/ScreenContainer";

// eslint-disable-next-line @typescript-eslint/no-explicit-any -- any processor, its types are read below
type AnyProcessor = Processor<any, any>;
// Both parameters inferred at once: the container is invariant in each, so matching one against `unknown` fails
type StateOf<P> = P extends Processor<infer S, infer _E> ? S : never;
type EffectOf<P> = P extends Processor<infer _S, infer E> ? E : never;

/**
 * Creates the processor of a screen once, binds it to the screen being shown and subscribes to its state.
 *
 * `onEffect` receives the one-shot effects; it may change between renders, the latest one is used.
 */
export function useProcessor<P extends AnyProcessor>(
  create: () => P,
  onEffect?: (effect: EffectOf<P>) => void,
): [StateOf<P>, P] {
  const [processor] = useState(create);
  const state = useStore(processor.container.store) as StateOf<P>;

  const effectHandler = useRef(onEffect);
  useEffect(() => {
    effectHandler.current = onEffect;
  });

  useEffect(() => {
    const container = processor.container;
    container.attach();
    const unsubscribe = container.subscribe((effect: EffectOf<P>) =>
      effectHandler.current?.(effect),
    );
    processor.start?.();
    return () => {
      processor.stop?.();
      unsubscribe();
      container.detach();
    };
  }, [processor]);

  return [state, processor];
}

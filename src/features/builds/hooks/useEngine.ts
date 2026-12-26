// The one way a screen asks the engine. The answer on screen stays until the new one arrives, only
// the answer to the latest question is shown, and a question already answered, or prepared, is not
// shown as unanswered: its answer is there on the first render.
import { useEffect, useRef, useState } from 'react';
import { useService } from '../../../shared/hooks/services.tsx';
import { EngineService } from '../EngineService.ts';
import type { Question } from '../question.ts';
import { StaleBase } from '../StaleBase.ts';

// `of` is the question `value` answers: it may still be the one before.
interface State<T> { of: string | null; value: T | undefined; error: unknown }

const NONE = { of: null, value: undefined, error: null };

// null asks nothing.
export function useEngine<T>(question: Question<T> | null): { value: T | undefined; error: unknown } {
  const engine = useService(EngineService);
  const key = question?.key ?? null;
  const [state, setState] = useState<State<T>>(NONE);
  const latest = useRef(key);
  latest.current = key;
  const shown = useRef<T>(undefined);
  let value: T | undefined;
  // Worked out ahead for this question, it beats the answer to another one left on screen: a window
  // that turns to another champion is the same instance.
  if (key !== null) value = engine.views.peek<T>(key) ?? (state.of === key ? state.value : engine.views.handedTo<T>(key) ?? state.value);
  shown.current = value;
  useEffect(() => {
    // Asking nothing forgets the answer: the next one starts from a blank.
    if (!question) { setState(NONE); return; }
    const { key, ask, alsoFor } = question;
    const show = (answer: T) => setState({ of: key, value: answer, error: null });
    const answered = engine.views.peek<T>(key);
    // Kept in the state too, so that it stays while the next question is being answered.
    if (answered !== undefined) { show(answered); return; }
    const handed = engine.views.handedTo<T>(key);
    if (handed !== undefined) show(handed);
    let left = false;
    const publish = (partial: T) => {
      const wanted = !left && latest.current === key;
      if (wanted) show(partial);
      return wanted;
    };
    ask(publish, shown.current).then(
      (answer) => {
        for (const also of [key, ...(alsoFor?.(answer) ?? [])]) engine.views.keep(also, answer);
        publish(answer);
      },
      (error) => {
        if (error instanceof StaleBase || latest.current !== key) return;
        console.error('[engine]', error);
        setState((s) => ({ ...s, error }));
      },
    );
    return () => { left = true; };
    // The key stands for everything `ask` reads.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key, engine]);
  return { value, error: value === undefined && key !== null ? state.error : null };
}

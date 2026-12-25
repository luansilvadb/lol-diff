// The one way a screen asks the engine. The answer on screen stays until the new one arrives, only
// the answer to the latest question is shown, and a question already answered is not asked again:
// its answer is there on the first render.
import { useEffect, useRef, useState } from 'react';
import { useService } from '../../../shared/hooks/services.tsx';
import { EngineService } from '../EngineService.ts';
import type { Question } from '../question.ts';
import { StaleBase } from '../StaleBase.ts';

// null asks nothing.
export function useEngine<T>(question: Question<T> | null): { value: T | undefined; error: unknown } {
  const engine = useService(EngineService);
  const key = question?.key ?? null;
  const [state, setState] = useState<{ value: T | undefined; error: unknown }>({ value: undefined, error: null });
  const latest = useRef(key);
  latest.current = key;
  const shown = useRef<T>(undefined);
  const kept = key === null ? undefined : engine.views.peek<T>(key);
  const value = key === null ? undefined : kept ?? state.value;
  shown.current = value;
  useEffect(() => {
    // Asking nothing forgets the answer: the next one starts from a blank.
    if (!question) { setState({ value: undefined, error: null }); return; }
    const { key, ask, alsoFor } = question;
    const answered = engine.views.peek<T>(key);
    // Kept in the state too, so that it stays while the next question is being answered.
    if (answered !== undefined) { setState({ value: answered, error: null }); return; }
    const publish = (partial: T) => { if (latest.current === key) setState({ value: partial, error: null }); };
    ask(publish, shown.current).then(
      (answer) => {
        for (const also of [key, ...(alsoFor?.(answer) ?? [])]) engine.views.keep(also, answer);
        publish(answer);
      },
      (error) => {
        if (error instanceof StaleBase || latest.current !== key) return;
        console.error('[engine]', error);
        setState((s) => ({ value: s.value, error }));
      },
    );
    // The key stands for everything `ask` reads.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key, engine]);
  return { value, error: value === undefined && key !== null ? state.error : null };
}

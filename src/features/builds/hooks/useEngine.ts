// The one way a screen asks the engine. The answer on screen stays until the new one arrives, only
// the answer to the latest question is shown, and a question already answered, or prepared, has its
// answer there on the first render.
import { useEffect, useState } from 'react';
import { useService } from '../../../shared/hooks/services.tsx';
import { EngineService } from '../EngineService.ts';
import type { Question } from '../question.ts';
import { StaleBase } from '../StaleBase.ts';

// `old`: the value is still the answer to the question before. `error` is of the question asked now:
// over an old value it says that no other is on the way.
interface Shown<T> { value: T | undefined; error: unknown; old: boolean }

// The questions that `value` and `error` answer.
interface State<T> { of: string | null; value: T | undefined; failed: string | null; error: unknown }

const NONE = { of: null, value: undefined, failed: null, error: null };

// null asks nothing.
export function useEngine<T>(question: Question<T> | null): Shown<T> {
  const { answers } = useService(EngineService);
  const key = question?.key ?? null;
  const [state, setState] = useState<State<T>>(NONE);
  const own = key === null ? undefined : answers.peek<T>(key) ?? (state.of === key ? state.value : undefined);
  const value = key === null ? undefined : own ?? state.value;
  useEffect(() => {
    // Asking nothing forgets the answer: the next one starts from a blank.
    if (!question) { setState(NONE); return; }
    const { key: of, ask } = question;
    let left = false;
    answers.ask(of, () => ask(value)).then(
      (answer) => { if (!left) setState({ of, value: answer, failed: null, error: null }); },
      (error) => {
        if (left || error instanceof StaleBase) return;
        console.error('[engine]', error);
        setState((s) => ({ ...s, failed: of, error }));
      },
    );
    return () => { left = true; };
    // The key stands for everything `ask` reads.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key, answers]);
  return { value, error: key !== null && state.failed === key ? state.error : null, old: own === undefined && value !== undefined };
}

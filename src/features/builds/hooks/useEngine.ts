// The one way a screen asks the engine. The answer on screen stays until the new one arrives, only
// the answer to the latest question is shown, and a question already answered, or prepared, is not
// shown as unanswered: its answer is there on the first render.
import { useEffect, useRef, useState } from 'react';
import { useService } from '../../../shared/hooks/services.tsx';
import type { Answers } from '../Answers.ts';
import { EngineService } from '../EngineService.ts';
import type { Question } from '../question.ts';
import { StaleBase } from '../StaleBase.ts';

// `old`: the value is still the answer to the question before. `error` is of the question asked now:
// over an old value it says that no other is on the way.
interface Shown<T> { value: T | undefined; error: unknown; old: boolean }

// The questions that `value` and `error` answer.
interface State<T> { of: string | null; value: T | undefined; failed: string | null; error: unknown }

const NONE = { of: null, value: undefined, failed: null, error: null };

function shownFor<T>(key: string | null, state: State<T>, views: Answers): Shown<T> {
  if (key === null) return { value: undefined, error: null, old: false };
  // Worked out ahead for this question, it beats the answer to another one left on screen: a window
  // that turns to another champion is the same instance.
  const own = views.peek<T>(key) ?? (state.of === key ? state.value : views.handedTo<T>(key));
  const value = own ?? state.value;
  return { value, error: state.failed === key ? state.error : null, old: own === undefined && value !== undefined };
}

// null asks nothing.
export function useEngine<T>(question: Question<T> | null): Shown<T> {
  const engine = useService(EngineService);
  const key = question?.key ?? null;
  const [state, setState] = useState<State<T>>(NONE);
  const latest = useRef(key);
  latest.current = key;
  const shown = shownFor(key, state, engine.views);
  const last = useRef<T>(undefined);
  last.current = shown.value;
  useEffect(() => {
    // Asking nothing forgets the answer: the next one starts from a blank.
    if (!question) { setState(NONE); return; }
    const { key, ask, alsoFor, failed } = question;
    const show = (answer: T) => setState({ of: key, value: answer, failed: null, error: null });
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
    ask(publish, last.current).then(
      (answer) => {
        if (!failed?.(answer)) for (const also of [key, ...(alsoFor?.(answer) ?? [])]) engine.views.keep(also, answer);
        publish(answer);
      },
      (error) => {
        if (error instanceof StaleBase || latest.current !== key) return;
        console.error('[engine]', error);
        setState((s) => ({ ...s, failed: key, error }));
      },
    );
    return () => { left = true; };
    // The key stands for everything `ask` reads.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key, engine]);
  return shown;
}

// The slot the champion selector is filling; closing it gives the focus back to that slot.
import { useEffect, useRef, useState } from 'react';
import { targetId } from '../picker.ts';
import type { Target } from '../types.ts';

export function usePickerTarget() {
  const [target, setTarget] = useState<Target | null>(null);
  const back = useRef<Target | null>(null);
  useEffect(() => {
    if (target || !back.current) return;
    document.getElementById(targetId(back.current))?.focus();
    back.current = null;
  }, [target]);
  return {
    target,
    open: setTarget,
    close: () => { back.current = target; setTarget(null); },
    // Leaves the focus where the player is.
    dismiss: () => setTarget(null),
  };
}

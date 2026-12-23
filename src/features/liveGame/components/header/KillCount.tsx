// A team's kills in the scoreboard, which jump with each one.
import { useRef } from 'react';
import { useBump } from '../../../../shared/hooks/useBump.ts';

export function KillCount({ kills, side }: { kills: number; side: 'ally' | 'enemy' }) {
  const ref = useRef<HTMLElement>(null);
  useBump(ref, kills, 1.45);
  return <strong ref={ref} className={`lv-kills ${side} cap num`}>{kills}</strong>;
}

// The points in one ability, which jumps when it gets another; a dash while the game does not
// report them.
import { useRef } from 'react';
import { useBump } from '../../../../shared/hooks/useBump.ts';

interface Props { slot: string; name?: string; icon?: string; points: number | null }

export function SkillPoint({ slot, name, icon, points }: Props) {
  const ref = useRef<HTMLLIElement>(null);
  useBump(ref, points, 1.25);
  return (
    <li ref={ref} title={name}>
      {icon ? <img src={icon} alt="" /> : null}
      <span>{slot} <strong className="num">{points ?? '–'}</strong></span>
    </li>
  );
}

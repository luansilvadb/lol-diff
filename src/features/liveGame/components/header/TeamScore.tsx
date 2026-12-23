// One side of the scoreboard: the team's name over the objectives it took, which jump with each
// new one.
import { useRef } from 'react';
import type { Objectives } from '../../../../core/live/types.ts';
import { useBump } from '../../../../shared/hooks/useBump.ts';
import { useT } from '../../../../shared/i18n/useT.ts';
import { objectiveCounts } from '../../headline.ts';

export function TeamScore({ objectives, side }: { objectives: Objectives; side: 'ally' | 'enemy' }) {
  const t = useT();
  const taken = objectiveCounts(objectives);
  const words = taken.map(({ key, n }) => t(`live.took.${key}${n === 1 ? 'One' : ''}`, { n }));
  const line = useRef<HTMLSpanElement>(null);
  useBump(line, words.join(), 1.1);
  // On hover, the whole list (the line is cut when the window is short of room) and which dragons.
  const dragons = objectives.dragons.map((d) => t(`dragon.${d}`)).join(', ');
  return (
    <div className={`lv-side ${side}`} title={[words.join(', '), dragons].filter(Boolean).join('\n') || undefined}>
      <strong>{t(side === 'ally' ? 'draft.allies' : 'draft.enemies')}</strong>
      <span ref={line}>{words.length ? words.join(', ') : t('live.tookNone')}</span>
    </div>
  );
}

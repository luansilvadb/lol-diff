// The ability to level next, with a nudge when a point is waiting, or that there is none left.
import { useRef } from 'react';
import type { NextSkill } from '../../../../core/recommendation/generatedTypes.ts';
import { useBump } from '../../../../shared/hooks/useBump.ts';
import { useT } from '../../../../shared/i18n/useT.ts';
import { useGameData, type UiChampion } from '../../../database/index.ts';

// `next`: null once every point is spent, undefined when nobody knows the order. `spell` is the
// ability it names, `pending` a point to spend now.
interface Props { next: NextSkill | null | undefined; spell: UiChampion['spells'][number] | undefined; pending: boolean }

export function SkillHead({ next, spell, pending }: Props) {
  const t = useT();
  const data = useGameData();
  const key = useRef<HTMLElement>(null);
  useBump(key, next ? next.level : null);
  const name = next === undefined ? '–' : next ? spell?.name ?? next.key : t('live.skillsDone');
  return (
    <div className="lv-skill-head">
      {spell ? <img src={data.asset(spell.icon)} alt="" /> : null}
      <div>
        <span>{next ? t(pending ? 'live.skillFree' : 'live.skillAt', { level: next.level }) : t('live.nextSkill')}</span>
        <h2 className="cap">{name}</h2>
      </div>
      {next ? <strong ref={key} className="lv-key cap">{next.key}</strong> : null}
    </div>
  );
}

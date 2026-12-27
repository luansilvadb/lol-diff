// The ability to level next, with a nudge when a point is waiting, or that there is none left.
import { useRef } from 'react';
import type { NextSkill } from '../../../../core/recommendation/generatedTypes.ts';
import { useBump } from '../../../../shared/hooks/useBump.ts';
import { useT } from '../../../../shared/i18n/useT.ts';
import { Ghost } from '../../../builds/index.ts';
import { useGameData, type UiChampion } from '../../../database/index.ts';

// `next`: null once every point is spent, undefined while nobody worked the order out. `spell` is the
// ability it names, `pending` a point to spend now.
interface Props { next: NextSkill | null | undefined; waiting: boolean; spell: UiChampion['spells'][number] | undefined; pending: boolean }

export function SkillHead({ next, waiting, spell, pending }: Props) {
  const t = useT();
  const data = useGameData();
  const key = useRef<HTMLElement>(null);
  useBump(key, next ? next.level : null);
  const name = next === undefined ? '–' : next ? spell?.name ?? next.key : t('live.skillsDone');
  return (
    <div className="lv-skill-head">
      {spell ? <img src={data.asset(spell.icon)} alt="" /> : waiting ? <Ghost shape="lv-skill-icon" /> : null}
      <div>
        <span>{next ? t(pending ? 'live.skillFree' : 'live.skillAt', { level: next.level }) : t('live.nextSkill')}</span>
        {waiting ? <Ghost shape="line" /> : <h2 className="cap">{name}</h2>}
      </div>
      {next ? <strong ref={key} className="lv-key cap">{next.key}</strong> : null}
    </div>
  );
}

// The order to level the skills, over the champion's abilities (given by the page).
import type { ReactNode } from 'react';
import type { Build } from '../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { priorityText } from '../skills.ts';
import { SkillTable } from './SkillTable.tsx';

export function SkillsCard({ build, children }: { build: Build | null; children: ReactNode }) {
  const t = useT();
  const skills = build?.skills;
  return (
    <section className="sup cp-card cp-skills">
      <div className="cp-head">
        <h2 className="cap">{t('champion.abilities')}</h2>
        {skills?.max.length ? <span>{t('loadout.priority', { order: priorityText(skills.max, t('loadout.then')) })}</span> : null}
      </div>
      {skills?.levels ? <SkillTable levels={skills.levels} max={skills.max} /> : null}
      {skills && !skills.levels ? <p className="cp-hint">{t('loadout.noTable')}</p> : null}
      {skills?.levels && !skills.known ? <p className="cp-hint">{t('loadout.heuristic')}</p> : null}
      {children}
    </section>
  );
}

// The order to level the skills, over the champion's abilities (given by the page).
import type { ReactNode } from 'react';
import type { Build } from '../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { priorityText } from '../skills.ts';
import type { Found } from '../tuning.ts';
import { GhostSkills } from './GhostSkills.tsx';
import { SkillTable } from './SkillTable.tsx';

export function SkillsCard({ build, found, children }: { build: Build | null; found: Found; children: ReactNode }) {
  const t = useT();
  const skills = found.runes ? build?.skills : null;
  return (
    <section className="sup cp-card cp-skills">
      <div className="cp-head">
        <h2 className="cap">{t('champion.abilities')}</h2>
        {skills?.max.length ? <span>{t('loadout.priority', { order: priorityText(skills.max, t('loadout.then')) })}</span> : null}
      </div>
      {skills?.levels ? <SkillTable levels={skills.levels} max={skills.max} /> : null}
      {skills && !skills.levels ? <p className="cp-hint">{t('loadout.noTable')}</p> : null}
      {skills || found.failed ? null : <GhostSkills />}
      {children}
    </section>
  );
}

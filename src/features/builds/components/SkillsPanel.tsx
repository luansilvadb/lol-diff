// The skill order for the loadout panels: the max order and the level table.
import type { Build } from '../../../core/engine/types.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { priorityText } from '../skills.ts';
import { SkillTable } from './SkillTable.tsx';

export function SkillsPanel({ build, level = null }: { build: Build; level?: number | null }) {
  const t = useT();
  const { max, levels, known } = build.skills;
  return (
    <section className="sup loadout-card">
      <div className="loadout-head">
        <h2 className="cap">{t('loadout.skills')}</h2>
        {max.length ? <span className="muted">{t('loadout.priority', { order: priorityText(max, t('loadout.then')) })}</span> : null}
      </div>
      {levels ? <SkillTable levels={levels} max={max} level={level} /> : <p className="muted small">{t('loadout.noTable')}</p>}
      {levels && !known ? <p className="muted small">{t('loadout.heuristic')}</p> : null}
    </section>
  );
}

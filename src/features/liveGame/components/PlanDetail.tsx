// The whole team plan: style, every line of how to play it, the team's gaps and what the
// enemies want.
import type { TeamNotes } from '../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../shared/i18n/useT.ts';

export function PlanDetail({ composition }: { composition: TeamNotes['composition'] }) {
  const t = useT();
  const { allies, enemies } = composition;
  return (
    <div className="ld-detail">
      {allies ? (
        <>
          <h3 className="ld-ally">{t('comp.title')}<span className="chip">{t(`comp.style.${allies.style}`)}</span></h3>
          <p className="muted small">{t('comp.hint')}</p>
          <ul className="tips">{allies.plan.map((line) => <li key={line.key}>{t(line.key, line.params)}</li>)}</ul>
          {allies.warnings.length ? (
            <>
              <h4>{t('comp.warnings')}</h4>
              <ul className="tips">{allies.warnings.map((w) => <li key={w.key}>{t(w.key)}</li>)}</ul>
            </>
          ) : null}
        </>
      ) : null}
      {enemies ? (
        <>
          <h3 className="ld-enemy">{t('comp.enemyLabel')}<span className="chip minus">{t(`comp.style.${enemies.style}`)}</span></h3>
          <p>{t(enemies.enemyLine.key, enemies.enemyLine.params)}</p>
        </>
      ) : null}
    </div>
  );
}

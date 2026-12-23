// A team's plan in one line, at the foot of its column; the full one is in the details window.
import type { Composition } from '../../../core/engine/team/composition.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import type { Side } from '../types.ts';

export function TeamPlan({ side, composition }: { side: Side; composition: Composition | null }) {
  const t = useT();
  const enemy = side === 'enemy';
  const style = composition ? t(`comp.style.${composition.style}`) : '';
  const title = composition
    ? t(enemy ? 'draft.enemyPlan' : 'draft.teamPlan', { style: style.charAt(0).toLowerCase() + style.slice(1) })
    : t(enemy ? 'draft.enemyPlanTitle' : 'comp.title');
  const line = composition ? (enemy ? composition.enemyLine : composition.plan[0]) : null;
  return (
    <div className="draft-plan">
      <strong>{title}</strong>
      <span>{line ? t(line.key, line.params) : t(enemy ? 'draft.enemyPlanEmpty' : 'draft.planEmpty')}</span>
    </div>
  );
}

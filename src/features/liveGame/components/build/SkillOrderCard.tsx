// Which ability to put each of the 18 points in: what is past is bare, the next one lit.
import type { Build } from '../../../../core/engine/types.ts';
import type { PlayingGame } from '../../../../core/live/types.ts';
import { useT } from '../../../../shared/i18n/useT.ts';
import { nextSkill } from '../../gameModel.ts';

export function SkillOrderCard({ build, game }: { build: Build; game: PlayingGame }) {
  const t = useT();
  const { levels, max, known } = build.skills;
  const next = nextSkill(build, game);
  const at = levels ? (next ? next.level - 1 : levels.length) : 0;
  return (
    <section className="sup lv-card lv-order-skills">
      <div className="lv-card-head">
        <h2 className="cap">{t('loadout.skills')}</h2>
        <span>{t('live.priority', { keys: max.join(', ') })}</span>
      </div>
      {levels ? (
        <ol>
          {levels.map((key, i) => (
            <li key={i} className={`${i < at ? 'used' : i === at ? 'now' : ''} ${key === 'R' ? 'ult' : ''}`}
              title={t('live.levelKey', { n: i + 1, key })} aria-current={i === at ? 'step' : undefined}>{key}</li>
          ))}
        </ol>
      ) : <p className="lv-note">{t('loadout.noTable')}</p>}
      {levels && !known ? <p className="lv-note">{t('loadout.heuristic')}</p> : null}
    </section>
  );
}

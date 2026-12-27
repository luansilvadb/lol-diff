// Which ability to put each of the 18 points in: what is past is bare, the next one lit.
import { useT } from '../../../../shared/i18n/useT.ts';
import type { GameBuild } from '../../gameModel.ts';

const Waiting = () => <ol aria-hidden="true">{Array.from({ length: 18 }, (_, i) => <li key={i} className="ghost-shape" />)}</ol>;

export function SkillOrderCard({ data }: { data: GameBuild | null }) {
  const t = useT();
  const next = data?.nextSkill;
  const { levels, max } = data?.build.skills ?? { levels: null, max: [] };
  const at = levels ? (next ? next.level - 1 : levels.length) : 0;
  return (
    <section className="sup lv-card lv-order-skills">
      <div className="lv-card-head">
        <h2 className="cap">{t('loadout.skills')}</h2>
        {data ? <span>{t('live.priority', { keys: max.join(', ') })}</span> : null}
      </div>
      {!data ? <Waiting /> : levels ? (
        <ol>
          {levels.map((key, i) => (
            <li key={i} className={`${i < at ? 'used' : i === at ? 'now' : ''} ${key === 'R' ? 'ult' : ''}`}
              title={t('live.levelKey', { n: i + 1, key })} aria-current={i === at ? 'step' : undefined}>{key}</li>
          ))}
        </ol>
      ) : <p className="lv-note">{t('loadout.noTable')}</p>}
    </section>
  );
}

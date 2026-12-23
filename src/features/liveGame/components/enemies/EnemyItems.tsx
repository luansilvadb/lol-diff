// The enemy's items with their prices and what they add up to.
import type { LivePlayer } from '../../../../core/live/types.ts';
import { useT, useTranslator } from '../../../../shared/i18n/useT.ts';
import { ItemIcon, useGameData } from '../../../database/index.ts';
import { itemStats, statSummary } from '../../enemyStats.ts';
import { fmtNum } from '../../format.ts';

export function EnemyItems({ player: p }: { player: LivePlayer }) {
  const t = useT();
  const { locale } = useTranslator();
  const data = useGameData();
  const list = data.bought(p.items);
  const summary = statSummary(t, itemStats(data, p.items));
  return (
    <div className="lv-enemy-items">
      <h3 className="cap">{t('live.itemsOf', { champ: p.championId ?? t('live.unknownChampion') })}</h3>
      {list.length ? (
        <ul>
          {list.map((id, i) => (
            <li key={`${id}-${i}`}>
              <ItemIcon id={id} /><span>{data.item(id)?.name}</span><span className="gold-text num">{fmtNum(locale, data.item(id)?.gold.total ?? 0)}</span>
            </li>
          ))}
        </ul>
      ) : <p className="lv-note">{t('player.noItems')}</p>}
      {summary ? <p className="lv-note">{t('live.addsUp', { stats: summary })}</p> : null}
    </div>
  );
}

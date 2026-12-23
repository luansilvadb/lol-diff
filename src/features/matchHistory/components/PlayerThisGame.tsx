// What the player has in this game: score, CS, level, item gold, vision and items.
import { kdaRatio, kdaText } from '../../../shared/lib/format.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { ItemList } from './ItemList.tsx';
import { StatTile } from './StatTile.tsx';
import type { SheetPlayer } from '../types.ts';

export function PlayerThisGame({ player: p }: { player: SheetPlayer }) {
  const t = useT();
  const s = p.scores;
  const { kills: k, deaths: d, assists: a } = s;
  return (
    <section>
      <h3 className="sub">{t('player.thisGame')}</h3>
      <div className="stat-tiles">
        <StatTile label="KDA" value={kdaText(k, d, a)} sub={kdaRatio(k, d, a)} />
        <StatTile label="CS" value={String(s.creepScore)} />
        {p.level ? <StatTile label={t('live.level')} value={String(p.level)} /> : null}
        {typeof p.itemGold === 'number' ? <StatTile label={t('live.itemGold')} value={String(p.itemGold)} /> : null}
        <StatTile label={t('live.vision')} value={String(Math.round(s.wardScore))} />
      </div>
      <ItemList ids={p.items} />
    </section>
  );
}

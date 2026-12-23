// The lane opponent: champion, rank and the items they bought. The word before the name says
// whose row this is, so the enemy colour is never the only sign.
import type { LivePlayer } from '../../../core/live/types.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { RankBadge } from '../../../shared/ui/RankBadge.tsx';
import { ChampIcon, ItemIcon, useGameData } from '../../database/index.ts';

export function WidgetOpponent({ opp }: { opp: LivePlayer | null }) {
  const t = useT();
  const data = useGameData();
  if (!opp) return <p className="w-note">{t('live.oppUnknown')}</p>;
  return (
    <div className="w-row">
      <ChampIcon id={opp.championId} />
      <div className="w-row-text">
        <div>{t('overlay.versus')} <strong className="w-enemy">{data.champName(opp.championId)}</strong></div>
        <RankBadge rank={opp.rank} compact />
      </div>
      <div className="w-opp-items">{data.bought(opp.items).map((id, i) => <ItemIcon key={`${id}-${i}`} id={id} nameOnly />)}</div>
    </div>
  );
}

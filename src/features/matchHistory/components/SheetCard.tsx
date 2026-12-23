// Who the player is: champion, name, side, rank, account level and what they took into the game.
import { useRef } from 'react';
import type { Rank } from '../../../core/lcu/types.ts';
import { useEntrance } from '../../../shared/hooks/useEntrance.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { RuneIcon, SummonerIcon, useGameData } from '../../database/index.ts';
import { seasonText, tierName } from '../historyText.ts';
import type { SheetAccount, SheetData } from '../hooks/useSheetData.ts';
import { rankText, riotId, sideText } from '../sheetCardText.ts';
import type { SheetPlayer } from '../types.ts';
import { SheetArt } from './SheetArt.tsx';

export function SheetCard({ player: p, ally, sheet }: { player: SheetPlayer; ally: boolean | null; sheet: SheetData }) {
  const t = useT();
  const data = useGameData();
  const side = sideText(p.position, ally, t);
  const card = useRef<HTMLDivElement>(null);
  useEntrance(card, null, { items: '.ficha-who > *', from: 'translateX(-24px)', delay: 0.06 });
  return (
    <div ref={card} className="ficha-card">
      {p.championId ? <SheetArt championId={p.championId} /> : null}
      <span className="ficha-veil" aria-hidden="true" />
      <div className="ficha-who">
        <h2 id="ficha-nome" className="disp">{data.champName(p.championId)}</h2>
        <span className="ficha-name">{sheet.self ? t('draft.you') : riotId(sheet.account, p.name) || t('player.hiddenName')}</span>
        {sheet.simulated ? <span className="ficha-soft">{t('player.simulated')}</span> : null}
        {side ? <strong className={ally === null ? undefined : ally ? 'ally' : 'enemy'}>{side}</strong> : null}
        <SheetStanding account={sheet.account} matchRank={p.rank} />
        <div className="ficha-loadout">
          {p.keystone ? <RuneIcon id={p.keystone} /> : null}
          {p.spells.filter(Boolean).map((id, i) => <SummonerIcon key={i} id={id} />)}
        </div>
      </div>
    </div>
  );
}

// The match's Solo rank stands in while the account has none to give.
function SheetStanding({ account, matchRank }: { account: SheetAccount | null; matchRank: Rank | null | undefined }) {
  const t = useT();
  const solo = account?.ranks?.solo ?? matchRank ?? null;
  const flex = account?.ranks?.flex;
  const rank = rankText(solo, t);
  const season = seasonText(solo, t);
  return (
    <>
      {rank ? <span className="num">{rank}</span> : null}
      {season ? <span className="num ficha-soft">{season}</span> : null}
      {flex?.tier ? <span className="num ficha-soft">{t('player.flexRank', { rank: tierName(flex, t) })}</span> : null}
      {account?.level ? <span className="num ficha-soft">{t('player.accountLevelLong', { n: account.level })}</span> : null}
    </>
  );
}

// Who the player is: champion, name, side, rank, account level and what they took into the game.
import { useT } from '../../../shared/i18n/useT.ts';
import { RuneIcon, SummonerIcon, useGameData } from '../../database/index.ts';
import { seasonText, tierName } from '../historyText.ts';
import type { SheetData } from '../hooks/useSheetData.ts';
import type { SheetPlayer } from '../types.ts';
import { SheetArt } from './SheetArt.tsx';

export function SheetCard({ player: p, ally, sheet }: { player: SheetPlayer; ally: boolean | null; sheet: SheetData }) {
  const t = useT();
  const data = useGameData();
  const account = sheet.account;
  const solo = account?.ranks?.solo ?? p.rank ?? null;
  const flex = account?.ranks?.flex;
  const riotId = account?.name ? `${account.name}${account.tag ? `#${account.tag}` : ''}` : p.name;
  const role = p.position ? t(`role.${p.position}`) : '';
  const side = ally === null ? role : [t(ally ? 'draft.allies' : 'player.enemy'), role.toLocaleLowerCase()].filter(Boolean).join(', ');
  const rank = solo?.tier ? [tierName(solo, t), t('rank.lp', { n: solo.lp ?? 0 })].join(', ')
    : solo?.previous ? t('history.unrankedBefore', { rank: tierName(solo.previous, t) }) : solo ? t('rank.unranked') : null;
  const season = seasonText(solo, t);
  return (
    <div className="ficha-card">
      {p.championId ? <SheetArt championId={p.championId} /> : null}
      <span className="ficha-veil" aria-hidden="true" />
      <div className="ficha-who">
        <h2 id="ficha-nome" className="disp">{data.champName(p.championId)}</h2>
        <span className="ficha-name">{sheet.self ? t('draft.you') : riotId || t('player.hiddenName')}</span>
        {sheet.simulated ? <span className="ficha-soft">{t('player.simulated')}</span> : null}
        {side ? <strong className={ally === null ? undefined : ally ? 'ally' : 'enemy'}>{side}</strong> : null}
        {rank ? <span className="num">{rank}</span> : null}
        {season ? <span className="num ficha-soft">{season}</span> : null}
        {flex?.tier ? <span className="num ficha-soft">{t('player.flexRank', { rank: tierName(flex, t) })}</span> : null}
        {account?.level ? <span className="num ficha-soft">{t('player.accountLevelLong', { n: account.level })}</span> : null}
        <div className="ficha-loadout">
          {p.keystone ? <RuneIcon id={p.keystone} /> : null}
          {p.spells.filter(Boolean).map((id, i) => <SummonerIcon key={i} id={id} />)}
        </div>
      </div>
    </div>
  );
}

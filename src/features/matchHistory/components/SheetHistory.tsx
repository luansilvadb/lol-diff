// The player's recent games on the sheet, or why there are none to show.
import { useT } from '../../../shared/i18n/useT.ts';
import type { SheetData } from '../hooks/useSheetData.ts';
import { sheetStats } from '../sheetModel.ts';
import type { SheetPlayer } from '../types.ts';
import { SheetGames } from './SheetGames.tsx';
import { SheetNotice } from './SheetNotice.tsx';
import { SheetOwn } from './SheetOwn.tsx';
import { SheetProfile } from './SheetProfile.tsx';
import { SheetRecent } from './SheetRecent.tsx';

export function SheetHistory({ player, sheet }: { player: SheetPlayer; sheet: SheetData }) {
  const t = useT();
  const { account } = sheet;
  if (!account) return <SheetNotice text={t(sheet.missing ?? 'player.failed')} />;
  const stats = sheetStats(account.games, account.puuid, player.championId);
  if (!stats.figures.games) {
    return <SheetNotice text={t(account.hidden ? 'player.historyHidden' : 'player.noGames')} />;
  }
  return (
    <>
      <SheetRecent stats={stats} championId={player.championId} />
      <div className={sheet.self ? 'ficha-columns own' : 'ficha-columns'}>
        <SheetProfile stats={stats} self={sheet.self} />
        {sheet.self ? <SheetOwn /> : <SheetGames rows={stats.last} />}
      </div>
    </>
  );
}

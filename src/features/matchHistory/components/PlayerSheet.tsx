// Player sheet: one player of a live or past match — what they have in this game and, from the
// League client, their rank, recent results, champions, roles and play style.
import { isDemoPuuid } from '../../../core/demo/players.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useAsync } from '../../../shared/hooks/useAsync.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { RankBadge } from '../../../shared/ui/RankBadge.tsx';
import { RoleBadge } from '../../../shared/ui/RoleBadge.tsx';
import { ClientService } from '../../client/index.ts';
import { ChampIcon, RuneIcon, SummonerIcon, useGameData } from '../../database/index.ts';
import { MatchHistoryService } from '../MatchHistoryService.ts';
import type { SheetPlayer } from '../types.ts';
import { PlayerRemote } from './PlayerRemote.tsx';
import { PlayerThisGame } from './PlayerThisGame.tsx';

export function PlayerSheet({ player: p, ally }: { player: SheetPlayer; ally: boolean | null }) {
  const t = useT();
  const data = useGameData();
  const history = useService(MatchHistoryService);
  const connected = useStore(useService(ClientService).store).lcu.connected;
  const reachable = !!p.puuid && (connected || isDemoPuuid(p.puuid));
  const remote = useAsync(() => (reachable && p.puuid ? history.player(p.puuid) : Promise.resolve(null)), [p.puuid, reachable]);
  const c = data.champ(p.championId);
  const status = !p.puuid ? t('player.noPuuid') : !reachable ? t('player.offline') : remote.error ? t('player.failed') : null;
  return (
    <div className="sheet">
      <div className="sheet-head">
        <ChampIcon id={p.championId} size="lg" />
        <div className="sheet-title">
          <h2>{c ? c.name : p.championId || '?'}</h2>
          <div className="muted">{p.name || t('player.hiddenName')}</div>
          <div className="chips">
            <RoleBadge role={p.position} />
            {ally === null ? null : <span className={`chip ${ally ? 'teal' : 'minus'}`}>{t(ally ? 'player.ally' : 'player.enemy')}</span>}
            <RankBadge rank={p.rank} />
          </div>
        </div>
        <div className="sheet-loadout">{p.spells.filter(Boolean).map((id, i) => <SummonerIcon key={i} id={id} />)}{p.keystone ? <RuneIcon id={p.keystone} /> : null}</div>
      </div>
      <PlayerThisGame player={p} />
      <section>
        <h3 className="sub">{t('player.history')}</h3>
        <div className="sheet-remote">
          {status ? <p className="muted">{status}</p> : remote.value ? <PlayerRemote data={remote.value} player={p} /> : <p className="muted">{t('player.loading')}</p>}
        </div>
      </section>
    </div>
  );
}

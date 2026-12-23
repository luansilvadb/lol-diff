// Every game of the account, filtered by type (and champion), sorted and grouped.
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { percent } from '../../../shared/lib/format.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { AccountService } from '../../account/index.ts';
import { ChampIcon, useGameData } from '../../database/index.ts';
import { QUEUE_TYPES } from '../historyModel.ts';
import { MatchHistoryService } from '../MatchHistoryService.ts';
import { buildMatchList, SORT_KEYS, type MatchFilters } from '../matchList.ts';
import { MatchRow } from './MatchRow.tsx';

export function MatchesTab({ ui, setUi }: { ui: MatchFilters; setUi: (ui: MatchFilters) => void }) {
  const t = useT();
  const data = useGameData();
  const { matches } = useStore(useService(MatchHistoryService).store);
  const { profile } = useStore(useService(AccountService).store);
  const { total, counts, shown, wins, groups } = buildMatchList(matches.games, profile?.puuid, ui, (id) => data.champName(id));
  if (!total) return <div className="card empty-state"><p>{t('history.noGames')}</p><p className="muted small">{t('history.noGamesHint')}</p></div>;
  const toggle = (id: number) => setUi({ ...ui, open: ui.open.includes(id) ? ui.open.filter((x) => x !== id) : [...ui.open, id] });
  return (
    <div className="tab-body">
      <div className="filters">
        <div className="chips">
          {['all', ...QUEUE_TYPES.filter((k) => counts[k])].map((k) => (
            <button key={k} className={`chip filter ${ui.type === k ? 'active' : ''}`} onClick={() => setUi({ ...ui, type: k })}>
              {k === 'all' ? t('history.allTypes') : t(`queue.${k}`)}<span className="muted">{String(k === 'all' ? total : counts[k])}</span>
            </button>
          ))}
        </div>
        <div className="spacer" />
        {ui.champ ? <button className="chip filter active" onClick={() => setUi({ ...ui, champ: null })}><ChampIcon id={ui.champ} size="xs" />{data.champName(ui.champ)}{' ×'}</button> : null}
        <label className="muted small sort-label">{t('history.sortBy')}
          <select className="select" value={ui.sort} onChange={(e) => setUi({ ...ui, sort: e.target.value })}>
            {SORT_KEYS.map((k) => <option key={k} value={k}>{t(`history.sort.${k}`)}</option>)}
          </select>
        </label>
      </div>
      <p className="muted small">{t('history.listSummary', { games: shown, wins, losses: shown - wins, pct: percent(wins, shown) })}</p>
      {groups.map((gr, i) => (
        <div className="match-group" key={gr.key || i}>
          {gr.key ? <h3 className="sub">{ui.sort === 'type' ? t(`queue.${gr.key}`) : data.champName(gr.key)}<span className="muted">{` · ${gr.rows.length} · ${percent(gr.wins, gr.rows.length)}%`}</span></h3> : null}
          <div className="hist-list">{gr.rows.map((r) => <MatchRow key={r.g.id} game={r.g} player={r.p} open={ui.open.includes(r.g.id)} onToggle={() => toggle(r.g.id)} />)}</div>
        </div>
      ))}
    </div>
  );
}

// Everything about how the account has been doing: who it is, its figures, the latest results
// and the charts.
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { AccountService } from '../../account/index.ts';
import { figuresOf, recentResults } from '../figures.ts';
import { accountRows } from '../matchList.ts';
import { MatchHistoryService } from '../MatchHistoryService.ts';
import { AccountPanel } from './AccountPanel.tsx';
import { PerformanceCharts } from './PerformanceCharts.tsx';
import { PerformanceFigures } from './PerformanceFigures.tsx';
import { ResultBars } from './ResultBars.tsx';

const RECENT = 30;

export function PerformanceTab() {
  const t = useT();
  const { matches } = useStore(useService(MatchHistoryService).store);
  const puuid = useStore(useService(AccountService).store).profile?.puuid;
  const rows = accountRows(matches.games, puuid);
  const a = matches.analysis;
  const results = recentResults(rows, RECENT);
  return (
    <div className="hs-scroll" tabIndex={0}>
      <div className="hs-perf-top">
        <AccountPanel />
        {a && a.games ? <PerformanceFigures figures={figuresOf(rows)} analysis={a} /> : <p className="sup hs-box">{t('history.noGames')}</p>}
      </div>
      {a && a.games ? (
        <>
          <section className="sup hs-box" aria-label={t('player.recent')}>
            <h2>{t('player.recent')}</h2>
            <ResultBars results={results} />
            <div className="hs-legend"><span>{t('history.stripAbove')}</span><span>{t('history.stripRecent', { n: results.length })}</span></div>
          </section>
          <PerformanceCharts analysis={a} />
        </>
      ) : null}
    </div>
  );
}

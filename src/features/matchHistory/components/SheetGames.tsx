// The player's latest games, one line each.
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { fmtDate } from '../../../shared/lib/format.ts';
import { ChampIcon, useGameData } from '../../database/index.ts';
import { agoLabel } from '../historyDates.ts';
import type { MatchRowData } from '../matchList.ts';
import { slashKda } from '../postGameText.ts';

export function SheetGames({ rows }: { rows: MatchRowData[] }) {
  const t = useT();
  const { locale } = useTranslator();
  const data = useGameData();
  return (
    <section aria-label={t('player.lastGames')}>
      <h3>{t('player.lastGames')}</h3>
      <ul className="ficha-games num">
        {rows.map(({ g, p }) => (
          <li key={g.id}>
            <span className="ficha-face" title={data.champName(p.champ)}><ChampIcon id={p.champ} size="xs" /></span>
            <strong className={p.win ? 'win' : 'loss'}>{t(p.win ? 'history.win' : 'history.loss')}</strong>
            <span>{t(`queue.${g.type}`)}</span>
            <span>{slashKda(p)}</span>
            <span>{t('history.csCount', { n: p.cs })}</span>
            <span className="ficha-ago" title={fmtDate(g.created, locale)}>{agoLabel(g.created, Date.now(), t)}</span>
          </li>
        ))}
      </ul>
    </section>
  );
}

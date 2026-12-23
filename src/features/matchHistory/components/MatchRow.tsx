// One game of the list: result and queue, champion and when, KDA, farm and build. Opens the
// match.
import { REMAKE_SECONDS } from '../../../core/matches/types.ts';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { ChampIcon, useGameData } from '../../database/index.ts';
import { whenLabel } from '../historyDates.ts';
import { oneDecimal } from '../historyText.ts';
import type { MatchRowData } from '../matchList.ts';
import { slashKda } from '../postGameText.ts';
import { ItemSlots } from './ItemSlots.tsx';

export function MatchRow({ row: { g, p }, recorded, onOpen }: { row: MatchRowData; recorded: boolean; onOpen: (id: string) => void }) {
  const t = useT();
  const { locale } = useTranslator();
  const data = useGameData();
  const remake = g.duration < REMAKE_SECONDS;
  const result = remake ? 'remake' : p.win ? 'win' : 'loss';
  const minutes = Math.floor(g.duration / 60);
  return (
    <button type="button" className="hs-row num" data-id={g.id} onClick={() => onOpen(String(g.id))}>
      <span className="hs-cell"><strong className={result}>{t(`history.${result}`)}</strong><span>{t(`queue.${g.type}`)}</span></span>
      <span className="hs-face" aria-hidden="true"><ChampIcon id={p.champ} /></span>
      <span className="hs-cell hs-name">
        <strong>
          {data.champName(p.champ)}
          {recorded ? <span className="hs-mark" role="img" aria-label={t('history.recorded')} title={t('history.recordedHint')} /> : null}
        </strong>
        <span>{`${whenLabel(g.created, Date.now(), locale, t)}, ${t('history.minutes', { n: minutes })}`}</span>
      </span>
      <span className="hs-cell">
        <strong>{slashKda(p)}</strong>
        <span>{t('history.kdaOf', { n: oneDecimal((p.k + p.a) / Math.max(1, p.d), locale) })}</span>
      </span>
      <span className="hs-cell">
        <strong>{t('history.csCount', { n: p.cs })}</strong>
        <span>{t('history.perMin', { n: oneDecimal(p.cs / Math.max(1, g.duration / 60), locale) })}</span>
      </span>
      <ItemSlots ids={p.items} />
    </button>
  );
}

// A match the app recorded: result, champion, lane opponent, figures and build. Opens the match;
// the button beside it takes it out of what the engine learns from, and the ones below close the gap.
import * as m from 'motion/react-m';
import type { HistoryEntry } from '../../../core/history/types.ts';
import { queueType } from '../../../core/matches/compactGame.ts';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { GLIDE } from '../../../shared/ui/motion/transitions.ts';
import { ChampIcon, useGameData } from '../../database/index.ts';
import { whenLabel } from '../historyDates.ts';
import { matchName, oneDecimal } from '../historyText.ts';
import { slashKda } from '../postGameText.ts';
import { ItemSlots } from './ItemSlots.tsx';

interface Props { game: HistoryEntry; onOpen: (id: string) => void; onRemove: () => void }

export function LearningRow({ game: g, onOpen, onRemove }: Props) {
  const t = useT();
  const { locale } = useTranslator();
  const data = useGameData();
  const result = g.win ? 'win' : 'loss';
  const kda = { k: g.kda.kills, d: g.kda.deaths, a: g.kda.assists };
  const minutes = Math.floor(g.duration / 60);
  return (
    <m.div className="hs-learn-row" exit={{ opacity: 0, height: 0, overflow: 'hidden', pointerEvents: 'none' }} transition={GLIDE}>
      <button type="button" className="hs-row num" data-id={g.id} onClick={() => onOpen(g.id)}>
        <span className="hs-cell">
          <strong className={result}>{t(`history.${result}`)}</strong>
          <span>{g.queueId === null ? '' : t(`queue.${queueType(g.queueId, '')}`)}</span>
        </span>
        <span className="hs-face" aria-hidden="true"><ChampIcon id={g.championId} /></span>
        <span className="hs-cell hs-name">
          <strong>{matchName(g, t, (id) => data.champName(id))}</strong>
          <span>{`${whenLabel(Date.parse(g.date), Date.now(), locale, t)}, ${t('history.minutes', { n: minutes })}`}</span>
        </span>
        <span className="hs-cell">
          <strong>{slashKda(kda)}</strong>
          <span>{t('history.kdaOf', { n: oneDecimal((kda.k + kda.a) / Math.max(1, kda.d), locale) })}</span>
        </span>
        <span className="hs-cell">
          <strong>{t('history.csCount', { n: g.cs })}</strong>
          <span>{t('history.perMin', { n: oneDecimal(g.cs / Math.max(1, g.duration / 60), locale) })}</span>
        </span>
        <ItemSlots ids={g.items} />
      </button>
      <button type="button" className="hs-remove" aria-label={t('history.remove')} title={t('history.remove')} onClick={onRemove}>×</button>
    </m.div>
  );
}

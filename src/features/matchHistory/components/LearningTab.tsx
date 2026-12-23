// The matches the app recorded itself (purchase timelines the engine learns from).
import { AnimatePresence } from 'motion/react';
import type { HistoryEntry } from '../../../core/history/types.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { percent } from '../../../shared/lib/format.ts';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { ModalController } from '../../../shared/ui/overlays/ModalController.tsx';
import { useGameData } from '../../database/index.ts';
import { whenLabel } from '../historyDates.ts';
import { matchName } from '../historyText.ts';
import { useListPlace } from '../hooks/useListPlace.ts';
import { MatchHistoryService } from '../MatchHistoryService.ts';
import { LearningRow } from './LearningRow.tsx';

export function LearningTab({ onOpen, focusId }: { onOpen: (id: string) => void; focusId: string | null }) {
  const t = useT();
  const { locale } = useTranslator();
  const data = useGameData();
  const service = useService(MatchHistoryService);
  const modal = useService(ModalController);
  const { history: list } = useStore(service.store);
  const place = useListPlace('history.learningScroll', focusId);
  const clear = async () => {
    if (await modal.confirm(t('history.clearTitle'), t('history.clearText'), t('history.clear'))) service.clear();
  };
  // Cancelling gives the focus back to the × (the modal does that). Once deleted, the row takes
  // its button with it: the focus goes on to the neighbouring match, or to the chosen tab.
  const remove = async (game: HistoryEntry) => {
    const when = whenLabel(Date.parse(game.date), Date.now(), locale, t);
    const title = t('history.removeTitle', { match: matchName(game, t, (id) => data.champName(id)), when });
    if (!(await modal.confirm(title, t('history.removeText'), t('history.removeConfirm')))) return;
    const current = service.store.get().history;
    const index = current.findIndex((g) => g.id === game.id);
    const next = current[index + 1] ?? current[index - 1];
    service.remove(game.id);
    const target = next ? `.hs-learn-row [data-id="${next.id}"]` : '.hs-tabs [aria-selected="true"]';
    requestAnimationFrame(() => document.querySelector<HTMLElement>(target)?.focus({ preventScroll: true }));
  };
  const wins = list.filter((g) => g.win).length;
  return (
    <section className="sup hs-panel hs-learning" aria-label={t('history.learnTitle')}>
      <div className="hs-box-head">
        <h2>{t('history.learnTitle')}</h2>
        {list.length ? <span className="hs-soft num">{t('history.summary', { games: list.length, wins, losses: list.length - wins, pct: percent(wins, list.length) })}</span> : null}
        {list.length ? <button type="button" className="btn small" onClick={() => { void clear(); }}>{t('history.clear')}</button> : null}
      </div>
      <p className="hs-soft hs-pad">{t(list.length ? 'history.learnHint' : 'history.emptyHint')}</p>
      <div className="hs-list" ref={place.ref} onScroll={place.onScroll}>
        <AnimatePresence initial={false}>
          {list.map((g) => <LearningRow key={g.id} game={g} onOpen={onOpen} onRemove={() => { void remove(g); }} />)}
        </AnimatePresence>
        {list.length ? null : <p className="hs-none">{t('history.empty')}</p>}
      </div>
    </section>
  );
}

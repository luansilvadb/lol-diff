// The matches the app recorded itself (purchase timelines the engine learns from).
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { percent } from '../../../shared/lib/format.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { ModalController } from '../../../shared/ui/overlays/ModalController.tsx';
import { useListPlace } from '../hooks/useListPlace.ts';
import { MatchHistoryService } from '../MatchHistoryService.ts';
import { LearningRow } from './LearningRow.tsx';

export function LearningTab({ onOpen, focusId }: { onOpen: (id: string) => void; focusId: string | null }) {
  const t = useT();
  const service = useService(MatchHistoryService);
  const modal = useService(ModalController);
  const { history: list } = useStore(service.store);
  const place = useListPlace('history.learningScroll', focusId);
  const clear = async () => {
    if (await modal.confirm(t('history.clearTitle'), t('history.clearText'), t('history.clear'))) service.clear();
  };
  // The removed row takes its button with it: the focus goes on to the neighbouring match.
  const remove = (index: number) => {
    const next = list[index + 1] ?? list[index - 1];
    service.remove(list[index].id);
    if (next) requestAnimationFrame(() => document.querySelector<HTMLElement>(`.hs-learn-row [data-id="${next.id}"]`)?.focus({ preventScroll: true }));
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
        {list.map((g, i) => <LearningRow key={g.id} game={g} onOpen={onOpen} onRemove={() => remove(i)} />)}
        {list.length ? null : <p className="hs-none">{t('history.empty')}</p>}
      </div>
    </section>
  );
}

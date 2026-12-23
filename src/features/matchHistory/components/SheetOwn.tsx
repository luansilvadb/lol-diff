// On the account's own sheet, its games are in History, with everything about each one.
import { useService } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { ModalController } from '../../../shared/ui/overlays/ModalController.tsx';
import { useOpenHistory } from '../hooks/useOpenHistory.ts';

export function SheetOwn() {
  const t = useT();
  const modal = useService(ModalController);
  const openHistory = useOpenHistory();
  return (
    <section className="ficha-own" aria-label={t('player.lastGames')}>
      <h3>{t('player.lastGames')}</h3>
      <div className="ficha-notice">
        <svg aria-hidden="true" width="44" height="44" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round"><path d="M4 12a8 8 0 1 0 2.6-5.9M4 4.5V8h3.5M12 8v4.4l3 1.8" /></svg>
        <p>{t('player.ownGames')}</p>
        <button type="button" className="btn" onClick={() => { modal.close(); openHistory({ tab: 'matches' }); }}>{t('player.openHistory')}</button>
      </div>
    </section>
  );
}

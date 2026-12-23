// The way into the simulated match, and out of it while it runs.
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Navigator } from '../../../shared/lib/Navigator.ts';
import { ToastController } from '../../../shared/ui/overlays/ToastController.ts';
import { useMaybeGameData } from '../../database/index.ts';
import { LiveGameService } from '../../liveGame/index.ts';
import { ArtImage } from './ArtImage.tsx';

export function DemoCard() {
  const t = useT();
  const live = useService(LiveGameService);
  const { demo } = useStore(live.store);
  const toast = useService(ToastController);
  const nav = useService(Navigator);
  const data = useMaybeGameData();
  const open = () => {
    if (demo || live.startDemo()) nav.navigate('live');
    else toast.show(t('demo.busy'), { error: true });
  };
  return (
    <div className="sup set-card set-demo">
      <ArtImage championId="Ahri" />
      <span className="set-demo-veil" aria-hidden="true" />
      <p>{t(data ? 'settings.demoText' : 'settings.demoNoData')}</p>
      <div className="set-demo-actions">
        {demo ? <button type="button" className="btn" onClick={() => live.stopDemo()}>{t('demo.stop')}</button> : null}
        <button type="button" className="btn primary" disabled={!data} onClick={open}>{t('settings.demoOpen')}</button>
      </div>
    </div>
  );
}

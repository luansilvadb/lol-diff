// The button that restarts the app into a downloaded update.
import { useService } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { AppUpdateService } from '../AppUpdateService.ts';

export function UpdateActions({ small = false }: { small?: boolean }) {
  const t = useT();
  const service = useService(AppUpdateService);
  return <button type="button" className={`btn primary ${small ? 'small' : ''}`} onClick={() => { void service.install(); }}>{t('appUpdate.install')}</button>;
}

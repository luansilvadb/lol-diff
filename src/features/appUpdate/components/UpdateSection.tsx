// The app's version in Settings: the state of its update and the button that goes with it.
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { AppUpdateService } from '../AppUpdateService.ts';
import { UpdateActions } from './UpdateActions.tsx';
import { updateStatus } from './updateStatus.ts';
import { VersionCard } from './VersionCard.tsx';

export function UpdateSection({ version }: { version: string }) {
  const t = useT();
  const service = useService(AppUpdateService);
  const status = updateStatus(useStore(service.store));
  return (
    <VersionCard title={version} status={t(status.key, status.params)} error={status.error} pct={status.pct}>
      {status.action === 'install' ? <UpdateActions /> : (
        <button type="button" className="btn" disabled={status.disabled} onClick={() => { void service.check(); }}>{t('appUpdate.check')}</button>
      )}
    </VersionCard>
  );
}

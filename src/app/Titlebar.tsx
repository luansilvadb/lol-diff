// The main window's title bar (the shared one in src/shared/ui/titlebar) with LoL Diff's status:
// client connection, game phase (with the mode when it matters), patch of the data (marked while new
// data cannot be fetched) and account.
import { windowFrame } from '../platform/index.ts';
import { useService, useStore } from '../shared/hooks/services.tsx';
import { useT } from '../shared/i18n/useT.ts';
import { fmtPatch } from '../shared/lib/format.ts';
import { TitleBar } from '../shared/ui/titlebar/index.ts';
import { AccountService } from '../features/account/index.ts';
import { ClientService } from '../features/client/index.ts';
import { useMaybeGameData } from '../features/database/index.ts';
import { LiveGameService } from '../features/liveGame/index.ts';
import { BrandMark } from './BrandMark.tsx';
import { FetchFailingMark } from './FetchFailingMark.tsx';
import { accountText, gamePhaseText } from './titleStatus.ts';

export function Titlebar() {
  const t = useT();
  const client = useStore(useService(ClientService).store);
  const { demo } = useStore(useService(LiveGameService).store);
  const { profile } = useStore(useService(AccountService).store);
  const data = useMaybeGameData();
  const labels = { minimize: t('window.minimize'), maximize: t('window.maximize'), restore: t('window.restore'), close: t('window.close') };
  return (
    <TitleBar icon={<BrandMark />} name={t('app.name')} labels={labels} frame={windowFrame}>
      <span className="title-status" id="lcu-status">{t(client.lcu.connected ? 'status.connected' : 'status.waiting')}</span>
      <span className="title-status" id="game-phase">{gamePhaseText(client, demo, t)}</span>
      <span className="title-status" id="patch">{data && data.meta ? t('status.patch', { version: fmtPatch(data.meta.version) }) : ''}</span>
      <FetchFailingMark />
      <span className="title-status" id="profile" title={t('status.profile')}>{accountText(profile)}</span>
    </TitleBar>
  );
}

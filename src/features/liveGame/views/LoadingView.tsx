// Pre-game: both teams while the match loads; otherwise why there is nothing to show.
import { isLoading } from '../../../core/navigation/stages.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Navigator } from '../../../shared/lib/Navigator.ts';
import { EmptyScreen } from '../../../shared/ui/EmptyScreen.tsx';
import { StageBar } from '../../../shared/ui/StageBar.tsx';
import { StageEmpty } from '../../../shared/ui/StageEmpty.tsx';
import { AccountService } from '../../account/index.ts';
import { ClientService } from '../../client/index.ts';
import { LoadingScreen } from '../components/LoadingScreen.tsx';
import { isPlaying } from '../gameModel.ts';
import { LiveGameService } from '../LiveGameService.ts';

export function LoadingView({ unsupported }: { unsupported: boolean }) {
  const t = useT();
  const nav = useService(Navigator);
  const { game, demo } = useStore(useService(LiveGameService).store);
  const { phase, roster } = useStore(useService(ClientService).store);
  const { profile } = useStore(useService(AccountService).store);
  const playing = isPlaying(game);

  const loading = isLoading({ phase, supported: !unsupported, draft: false, playing, demo });
  if (loading && roster && roster.length) {
    return <div className="ld-screen"><StageBar /><LoadingScreen roster={roster} puuid={profile ? profile.puuid : null} /></div>;
  }

  const note = () => {
    if (loading) return <StageEmpty title={t('loading.teams')} />;
    if (playing && !demo) {
      return (
        <StageEmpty title={t('loading.started')}>
          <button className="btn primary" onClick={() => nav.navigate('live')}>{t('loading.seeLive')}</button>
        </StageEmpty>
      );
    }
    return <StageEmpty title={t(unsupported ? 'mode.unsupported' : 'loading.empty')} hint={t(unsupported ? 'mode.unsupportedHint' : 'loading.emptyHint')} />;
  };
  return <EmptyScreen bar={<StageBar />}>{note()}</EmptyScreen>;
}

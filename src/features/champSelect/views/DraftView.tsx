// Draft view: the champion select as it happens or a draft set by hand, with the champion in
// focus, the counter-picks for the player's role and what to take into the match.
import { useEffect } from 'react';
import { useService } from '../../../shared/hooks/services.tsx';
import { EmptyScreen } from '../../../shared/ui/EmptyScreen.tsx';
import { StageBar } from '../../../shared/ui/StageBar.tsx';
import { foundOf } from '../../builds/index.ts';
import { ClientService } from '../../client/index.ts';
import { ChampSelectService } from '../ChampSelectService.ts';
import { DraftOrigin } from '../components/DraftOrigin.tsx';
import { LiveEmpty } from '../components/LiveEmpty.tsx';
import { UnsupportedNotice } from '../components/UnsupportedNotice.tsx';
import { useDraft } from '../hooks/useDraft.ts';
import { useDraftSource } from '../hooks/useDraftSource.ts';
import { DraftStage } from './DraftStage.tsx';

export function DraftView({ unsupported }: { unsupported: boolean }) {
  const service = useService(ChampSelectService);
  const client = useService(ClientService);
  const { source, model } = useDraftSource();
  // Above the stage, so that the draft on screen stays while another origin is worked out.
  const { value: screen, error, old } = useDraft(source, model);
  // With a draft on screen only its build is missing, and the strip says so.
  if (error && !screen) throw error;
  // Without a champion select, a chosen origin does not outlast the visit: the screen opens by hand.
  useEffect(() => () => { if (!client.store.get().draft) service.setSource(null); }, [service, client]);
  if (model) {
    if (screen) return <DraftStage key={screen.source} screen={screen} found={foundOf(screen, error, old)} model={model} source={source} unsupported={unsupported} />;
    // The tabs stay where they are while the first answer is on its way: without them they blink.
    return <div className="draft"><StageBar left={<DraftOrigin source={source} />} /></div>;
  }
  return (
    <EmptyScreen bar={<StageBar left={<DraftOrigin source={source} />} />}>
      {unsupported ? <UnsupportedNotice /> : null}
      <LiveEmpty />
    </EmptyScreen>
  );
}

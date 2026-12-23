// Everything about a champion in this draft that does not fit the screen: all the reasons, the
// setup compared with the client's, the full team plan, ally tips, briefs and more counters.
import { useRef } from 'react';
import { useService } from '../../../shared/hooks/services.tsx';
import { useEntrance } from '../../../shared/hooks/useEntrance.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { ModalController } from '../../../shared/ui/overlays/ModalController.tsx';
import { ReasonChip } from '../../../shared/ui/ReasonChip.tsx';
import { useDraft } from '../hooks/useDraft.ts';
import { useFocusBuild } from '../hooks/useFocusBuild.ts';
import { useRecAction } from '../hooks/useRecAction.ts';
import { useShowBuild } from '../hooks/useShowBuild.ts';
import type { DraftModel } from '../types.ts';
import { BriefList } from './BriefList.tsx';
import { CompositionPanel } from './CompositionPanel.tsx';
import { DetailsHead } from './DetailsHead.tsx';
import { DraftSetup } from './DraftSetup.tsx';
import { MoreCounters } from './MoreCounters.tsx';
import { SHOWN_RECS } from './RecStrip.tsx';
import { TeamTipsPanel } from './TeamTipsPanel.tsx';

// The list beyond the screen's counters is as long as the draft view used to be.
const ALL_RECS = 12;

interface Props { model: DraftModel; championId: string; onOpen: (championId: string) => void }

export function DetailsBody({ model, championId, onOpen }: Props) {
  const t = useT();
  const modal = useService(ModalController);
  const { opponent, all, me, mine, pick, notes } = useDraft(model, championId);
  const kit = useFocusBuild(model, championId, opponent);
  const showBuild = useShowBuild(model, opponent);
  const choose = useRecAction(model, mine, onOpen);
  const body = useRef<HTMLDivElement>(null);
  useEntrance(body, championId, { delay: 0.06 });
  return (
    <div ref={body} className="draft-details">
      <DetailsHead championId={championId} enemyId={opponent} onBuild={() => showBuild(championId)} />
      {pick?.reasons.length ? (
        <section>
          <h3 className="sub">{t('draft.why')}</h3>
          <div className="chips">{pick.reasons.map((r, i) => <ReasonChip key={i} reason={r} />)}</div>
        </section>
      ) : null}
      {kit ? <DraftSetup build={kit.build} guide={kit.guide} model={model} me={me} /> : <p className="muted">{t('common.loading')}</p>}
      <CompositionPanel notes={notes} />
      <TeamTipsPanel notes={notes} />
      <BriefList model={model} />
      <MoreCounters recs={all.slice(SHOWN_RECS, ALL_RECS)} onPick={(id) => { if (choose(id) === 'focused') modal.close(); }} />
    </div>
  );
}

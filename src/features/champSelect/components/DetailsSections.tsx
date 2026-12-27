// The sections of the details window, once the engine has answered for its champion.
import { useRef } from 'react';
import { useService } from '../../../shared/hooks/services.tsx';
import { useEntrance } from '../../../shared/hooks/useEntrance.ts';
import { ModalController } from '../../../shared/ui/overlays/ModalController.tsx';
import type { Found } from '../../builds/index.ts';
import type { DraftScreen } from '../draftScreen.ts';
import { useRecAction } from '../hooks/useRecAction.ts';
import { useShowBuild } from '../hooks/useShowBuild.ts';
import type { DraftModel } from '../types.ts';
import { DetailsHead } from './DetailsHead.tsx';
import { DraftSetup } from './DraftSetup.tsx';
import { MoreCounters } from './MoreCounters.tsx';
import { PickReasons } from './PickReasons.tsx';
import { SHOWN_RECS } from './RecStrip.tsx';

// The list beyond the screen's counters is as long as the draft view used to be.
const ALL_RECS = 12;

interface Props { screen: DraftScreen; found: Found; model: DraftModel; championId: string; onOpen: (championId: string) => void }

export function DetailsSections({ screen, found, model, championId, onOpen }: Props) {
  const modal = useService(ModalController);
  const { opponent, all, mine, pick, kit } = screen;
  const showBuild = useShowBuild(model, opponent);
  const choose = useRecAction(model, mine, onOpen);
  const body = useRef<HTMLDivElement>(null);
  useEntrance(body, championId, { delay: 0.06 });
  const me = screen.model.allies.find((a) => a.isMe);
  return (
    <div ref={body} className="draft-details">
      <DetailsHead championId={championId} enemyId={opponent} onBuild={() => showBuild(championId)} />
      {pick ? <PickReasons pick={pick} /> : null}
      <DraftSetup build={kit?.build ?? null} found={found} model={screen.model} me={me} />
      <MoreCounters recs={all.slice(SHOWN_RECS, ALL_RECS)} onPick={(id) => { if (choose(id) === 'focused') modal.close(); }} />
    </div>
  );
}

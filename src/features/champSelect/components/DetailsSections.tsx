// The sections of the details window, once the engine has answered for its champion.
import { useRef } from 'react';
import { useEntrance } from '../../../shared/hooks/useEntrance.ts';
import type { DraftScreen } from '../draftScreen.ts';
import { useShowBuild } from '../hooks/useShowBuild.ts';
import type { DraftModel } from '../types.ts';
import { DetailsHead } from './DetailsHead.tsx';
import { DraftSetup } from './DraftSetup.tsx';
import { PickReasons } from './PickReasons.tsx';

interface Props { screen: DraftScreen; model: DraftModel; championId: string }

export function DetailsSections({ screen, model, championId }: Props) {
  const { opponent, pick, build } = screen;
  const showBuild = useShowBuild(model, opponent);
  const body = useRef<HTMLDivElement>(null);
  useEntrance(body, championId, { delay: 0.06 });
  const me = screen.model.allies.find((a) => a.isMe);
  return (
    <div ref={body} className="draft-details">
      <DetailsHead championId={championId} enemyId={opponent} onBuild={() => showBuild(championId)} />
      {pick ? <PickReasons pick={pick} /> : null}
      <DraftSetup build={build} model={screen.model} me={me} />
    </div>
  );
}

// The draft on screen: both teams around the champion in focus (or the champion selector) and
// the counter-picks below.
import { AnimatePresence } from 'motion/react';
import { useT } from '../../../shared/i18n/useT.ts';
import { useBackdrop } from '../../../shared/ui/backdrop/useBackdrop.ts';
import { StageBar } from '../../../shared/ui/StageBar.tsx';
import type { Found } from '../../builds/index.ts';
import { ChampionSelector } from '../components/ChampionSelector.tsx';
import { DraftControls } from '../components/DraftControls.tsx';
import { DraftOrigin } from '../components/DraftOrigin.tsx';
import { FocusHero } from '../components/FocusHero.tsx';
import { LoadoutStrip } from '../components/LoadoutStrip.tsx';
import { RecStrip } from '../components/RecStrip.tsx';
import { TeamColumn } from '../components/TeamColumn.tsx';
import { UnsupportedNotice } from '../components/UnsupportedNotice.tsx';
import { useDetails } from '../hooks/useDetails.tsx';
import { usePickerTarget } from '../hooks/usePickerTarget.ts';
import { useRecAction } from '../hooks/useRecAction.ts';
import { useShowBuild } from '../hooks/useShowBuild.ts';
import type { DraftScreen } from '../draftScreen.ts';
import { targetId } from '../picker.ts';
import type { DraftModel, Source } from '../types.ts';

// `screen` is the engine's answer and the draft it is about, `found` how far it got with the build;
// `model` is the draft as it stands, which the controls act on.
interface Props { screen: DraftScreen; found: Found; model: DraftModel; source: Source; unsupported: boolean }

export function DraftStage({ screen, found, model, source, unsupported }: Props) {
  const t = useT();
  const { opponent, all, mine, focus, pick, kit } = screen;
  const picker = usePickerTarget();
  const openDetails = useDetails();
  const choose = useRecAction(model, mine, openDetails);
  const showBuild = useShowBuild(model, opponent);
  useBackdrop(focus, 'stage');
  const team = { model: screen.model, focus, opponent, target: picker.target, onTarget: picker.open };
  return (
    <div className="draft">
      <StageBar left={<DraftOrigin source={source} />} right={<DraftControls model={model} onChange={picker.dismiss} />} />
      <div className="draft-grid">
        <TeamColumn side="ally" {...team} />
        <div className="draft-center">
          {unsupported ? <UnsupportedNotice /> : null}
          {picker.target ? null : (
            <section className="draft-focus" aria-label={t('draft.focusLabel')}>
              {focus ? (
                <>
                  <FocusHero championId={focus} pick={pick} opponent={opponent} />
                  <LoadoutStrip build={kit?.build ?? null} found={found} live={model.live} onDetails={() => openDetails(focus)} onBuild={() => showBuild(focus)} />
                </>
              ) : <p>{t('draft.noResults')}</p>}
            </section>
          )}
          <AnimatePresence>
            {picker.target ? (
              <ChampionSelector key={targetId(picker.target)} model={model} target={picker.target} onClose={picker.close}
                scores={Object.fromEntries(all.map((r) => [r.id, r.score]))} measured={new Set(all.filter((r) => r.measured).map((r) => r.id))} />
            ) : null}
          </AnimatePresence>
        </div>
        <TeamColumn side="enemy" {...team} />
      </div>
      <RecStrip recs={all} focus={focus} role={screen.model.myRole} opponent={opponent} onPick={(id) => { picker.dismiss(); choose(id); }} />
    </div>
  );
}

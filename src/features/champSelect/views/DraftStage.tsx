// The draft on screen: both teams around the champion in focus (or the champion selector) and
// the counter-picks below.
import { useEffect } from 'react';
import { AnimatePresence } from 'motion/react';
import { useService } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { useBackdrop } from '../../../shared/ui/backdrop/useBackdrop.ts';
import { ModalController } from '../../../shared/ui/overlays/ModalController.tsx';
import { StageBar } from '../../../shared/ui/StageBar.tsx';
import { ChampionSelector } from '../components/ChampionSelector.tsx';
import { DraftControls } from '../components/DraftControls.tsx';
import { DraftOrigin } from '../components/DraftOrigin.tsx';
import { FocusHero } from '../components/FocusHero.tsx';
import { LoadoutStrip } from '../components/LoadoutStrip.tsx';
import { RecStrip } from '../components/RecStrip.tsx';
import { TeamColumn } from '../components/TeamColumn.tsx';
import { UnsupportedNotice } from '../components/UnsupportedNotice.tsx';
import { useDetails } from '../hooks/useDetails.tsx';
import { useDraft } from '../hooks/useDraft.ts';
import { useFocusBuild } from '../hooks/useFocusBuild.ts';
import { usePickerTarget } from '../hooks/usePickerTarget.ts';
import { useRecAction } from '../hooks/useRecAction.ts';
import { useShowBuild } from '../hooks/useShowBuild.ts';
import { targetId } from '../picker.ts';
import type { DraftModel, Source } from '../types.ts';

export function DraftStage({ model, source, unsupported }: { model: DraftModel; source: Source; unsupported: boolean }) {
  const t = useT();
  const modal = useService(ModalController);
  const { opponent, all, mine, focus, pick, notes } = useDraft(model);
  const kit = useFocusBuild(model, focus, opponent);
  const picker = usePickerTarget();
  const openDetails = useDetails();
  const choose = useRecAction(model, mine, openDetails);
  const showBuild = useShowBuild(model, opponent);
  useBackdrop(focus, 'stage');
  // The details window belongs to this draft: leaving it closes the window.
  useEffect(() => () => modal.close(), [modal]);
  const team = { model, focus, opponent, target: picker.target, onTarget: picker.open };
  return (
    <div className="draft">
      <StageBar left={<DraftOrigin source={source} />} right={<DraftControls model={model} onChange={picker.dismiss} />} />
      <div className="draft-grid">
        <TeamColumn side="ally" composition={notes.composition.allies} {...team} />
        <div className="draft-center">
          {unsupported ? <UnsupportedNotice /> : null}
          {picker.target ? null : (
            <section className="draft-focus" aria-label={t('draft.focusLabel')}>
              {focus ? (
                <>
                  <FocusHero championId={focus} pick={pick} opponent={opponent} />
                  <LoadoutStrip build={kit?.build ?? null} live={model.live} onDetails={() => openDetails(focus)} onBuild={() => showBuild(focus)} />
                </>
              ) : <p>{t('draft.noResults')}</p>}
            </section>
          )}
          <AnimatePresence>
            {picker.target ? (
              <ChampionSelector key={targetId(picker.target)} model={model} target={picker.target} onClose={picker.close}
                scores={Object.fromEntries(all.map((r) => [r.id, r.score]))} />
            ) : null}
          </AnimatePresence>
        </div>
        <TeamColumn side="enemy" composition={notes.composition.enemies} {...team} />
      </div>
      <RecStrip recs={all} focus={focus} role={model.myRole} opponent={opponent} onPick={(id) => { picker.dismiss(); choose(id); }} />
    </div>
  );
}

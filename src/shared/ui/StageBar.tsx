// The strip on top of every screen of the "Now" section: the four steps of a match, with room
// for the screen's own status on the left and controls on the right.
import type { ReactNode } from 'react';
import { STAGES } from '../../core/navigation/stages.ts';
import { useService, useStore } from '../hooks/services.tsx';
import { useT } from '../i18n/useT.ts';
import { Navigator } from '../lib/Navigator.ts';
import { ActiveLine } from './motion/ActiveLine.tsx';

export function StageBar({ left, right }: { left?: ReactNode; right?: ReactNode }) {
  const t = useT();
  const nav = useService(Navigator);
  const { name } = useStore(nav.store);
  return (
    <div className="stage-bar">
      <div className="stage-left">{left}</div>
      <nav aria-label={t('stage.label')}>
        <ol className="stages">
          {STAGES.map((stage) => (
            <li key={stage}>
              <button type="button" className="stage" aria-current={name === stage ? 'step' : undefined} onClick={() => nav.navigate(stage)}>
                {t(`stage.${stage}`)}
                {name === stage ? <ActiveLine group="stage" /> : null}
              </button>
            </li>
          ))}
        </ol>
      </nav>
      <div className="stage-right">{right}</div>
    </div>
  );
}

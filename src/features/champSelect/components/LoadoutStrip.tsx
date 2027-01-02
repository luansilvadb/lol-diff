// Keystone, summoner spells and starting items of the champion in focus, with what can be done
// with them.
import { useRef } from 'react';
import type { Build } from '../../../core/recommendation/generatedTypes.ts';
import { useEntrance } from '../../../shared/hooks/useEntrance.ts';
import { KitActions } from './KitActions.tsx';
import { KitIcons } from './KitIcons.tsx';
import { KitRunes } from './KitRunes.tsx';

interface Props { build: Build | null; live: boolean; onDetails: () => void; onBuild: () => void }

export function LoadoutStrip({ build, live, onDetails, onBuild }: Props) {
  const strip = useRef<HTMLDivElement>(null);
  // The same setup for another champion has nothing new to show.
  const shown = build && [build.runes?.selectedPerkIds[0], ...build.spells.ids, ...build.starters.map((s) => s.id)].join();
  useEntrance(strip, shown, { items: '.rune-icon, .draft-kit-icons span > *', from: 'scale(0.7)' });
  return (
    <div ref={strip} className="sup draft-kit">
      <KitRunes runes={build?.runes} failed={!build} onDetails={onDetails} />
      {build ? <KitIcons build={build} /> : null}
      <KitActions build={build} live={live} onBuild={onBuild} />
    </div>
  );
}

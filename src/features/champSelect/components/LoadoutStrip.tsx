// Keystone, summoner spells and starting items of the champion in focus, with what can be done
// with them. Each has its place from the start, and is drawn in it once it is worked out.
import { useRef } from 'react';
import type { Build } from '../../../core/recommendation/generatedTypes.ts';
import { useEntrance } from '../../../shared/hooks/useEntrance.ts';
import type { Found } from '../../builds/index.ts';
import { KitActions } from './KitActions.tsx';
import { KitIcons } from './KitIcons.tsx';
import { KitRunes } from './KitRunes.tsx';

interface Props { build: Build | null; found: Found; live: boolean; onDetails: () => void; onBuild: () => void }

export function LoadoutStrip({ build, found, live, onDetails, onBuild }: Props) {
  const strip = useRef<HTMLDivElement>(null);
  const [spells, starters] = [found.runes ? build?.spells.ids : null, found.items ? build?.starters : null];
  // The same setup for another champion has nothing new to show.
  useEntrance(strip, [build?.runes?.selectedPerkIds[0], ...(spells ?? [])].join(), { items: '.rune-icon, .draft-kit-spells > *', from: 'scale(0.7)' });
  useEntrance(strip, starters?.map((s) => s.id).join(), { items: '.draft-kit-starters > *', from: 'scale(0.7)' });
  return (
    <div ref={strip} className="sup draft-kit" aria-busy={!found.failed && (!found.items || found.again)}>
      <KitRunes runes={found.runes ? build?.runes : null} found={found} onDetails={onDetails} />
      {found.failed ? null : <KitIcons spells={spells} starters={starters} />}
      <KitActions build={build} final={found.runes && !found.again} live={live} onBuild={onBuild} />
    </div>
  );
}

// The player's champion in the top right of the window, fading into the night around it.
import * as m from 'motion/react-m';
import { useArtLayers } from '../../../shared/ui/backdrop/useArtLayers.ts';
import { EASE_OUT } from '../../../shared/ui/motion/transitions.ts';

export function PostGameArt({ champ }: { champ: string | null }) {
  const { current } = useArtLayers(champ ? { championId: champ, intensity: 'stage' } : null);
  if (!current) return null;
  return (
    <m.div key={current.url} className="pg-art" aria-hidden="true" initial={{ opacity: 0 }} animate={{ opacity: 1 }} transition={{ duration: 0.5 }}>
      <m.img src={current.url} alt="" initial={{ scale: 1.06 }} animate={{ scale: 1 }} transition={{ duration: 1.6, ease: EASE_OUT }} />
      <div className="pg-art-shade" />
    </m.div>
  );
}

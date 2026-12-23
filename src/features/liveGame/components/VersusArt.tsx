// The art behind the loading screen: the player's champion and the lane opponent's, split by a
// slanted line of light. Without an opponent the player's champion takes the whole window.
// Both close in on the line, which lights up as they meet.
import * as m from 'motion/react-m';
import { useArtLayers } from '../../../shared/ui/backdrop/useArtLayers.ts';
import { EASE_OUT } from '../../../shared/ui/motion/transitions.ts';

// Enlarged on the way in, so that no edge of the art shows.
const closeIn = (x: number) => ({ initial: { opacity: 0, scale: 1.12, x }, animate: { opacity: 1, scale: 1, x: 0 }, transition: { duration: 1.1, ease: EASE_OUT } });

const useArtUrl = (championId: string | null) =>
  useArtLayers(championId ? { championId, intensity: 'stage' } : null).current?.url ?? null;

export function VersusArt({ mine, theirs }: { mine: string | null; theirs: string | null }) {
  const left = useArtUrl(mine);
  const right = useArtUrl(theirs);
  if (!left) return null;
  return (
    <div className={`ld-art ${right ? 'split' : ''}`} aria-hidden="true">
      <m.img key={left} className="ld-art-mine" src={left} alt="" {...closeIn(-30)} />
      {right ? <m.img key={right} className="ld-art-theirs" src={right} alt="" {...closeIn(30)} /> : null}
      <div className="ld-art-shade" />
      {right ? <m.div className="ld-art-cut" initial={{ opacity: 0 }} animate={{ opacity: [0, 1, 0.6, 1] }} transition={{ duration: 0.9, delay: 0.35 }} /> : null}
    </div>
  );
}

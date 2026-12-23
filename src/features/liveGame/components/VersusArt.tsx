// The art behind the loading screen: the player's champion and the lane opponent's, split by a
// slanted line of light. Without an opponent the player's champion takes the whole window.
import { useArtLayers } from '../../../shared/ui/backdrop/useArtLayers.ts';

const useArtUrl = (championId: string | null) =>
  useArtLayers(championId ? { championId, intensity: 'stage' } : null).current?.url ?? null;

export function VersusArt({ mine, theirs }: { mine: string | null; theirs: string | null }) {
  const left = useArtUrl(mine);
  const right = useArtUrl(theirs);
  if (!left) return null;
  return (
    <div className={`ld-art ${right ? 'split' : ''}`} aria-hidden="true">
      <img className="ld-art-mine" src={left} alt="" />
      {right ? <img className="ld-art-theirs" src={right} alt="" /> : null}
      <div className="ld-art-shade" />
      {right ? <div className="ld-art-cut" /> : null}
    </div>
  );
}

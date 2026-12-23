// The player's champion in the top right of the window, fading into the night around it.
import { useArtLayers } from '../../../shared/ui/backdrop/useArtLayers.ts';

export function PostGameArt({ champ }: { champ: string | null }) {
  const { current } = useArtLayers(champ ? { championId: champ, intensity: 'stage' } : null);
  if (!current) return null;
  return (
    <div className="pg-art" aria-hidden="true">
      <img src={current.url} alt="" />
      <div className="pg-art-shade" />
    </div>
  );
}

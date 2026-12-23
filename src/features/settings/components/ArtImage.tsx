// A champion's art from Data Dragon; the next address is tried when one does not load, and
// without any (offline) the surface under it stays plain.
import { useState } from 'react';
import { champArtUrls } from '../../../shared/ui/backdrop/champArt.ts';

export function ArtImage({ championId }: { championId: string }) {
  const [attempt, setAttempt] = useState(0);
  const src = champArtUrls(championId)[attempt];
  return src ? <img className="set-art" src={src} alt="" onError={() => setAttempt(attempt + 1)} /> : null;
}

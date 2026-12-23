// The champion's art filling the sheet's left side; without it (offline) the panel stays plain.
import { useState } from 'react';
import { champArtUrls } from '../../../shared/ui/backdrop/champArt.ts';

export function SheetArt({ championId }: { championId: string }) {
  const [attempt, setAttempt] = useState(0);
  const src = champArtUrls(championId)[attempt];
  return src ? <img className="ficha-art" src={src} alt="" onError={() => setAttempt(attempt + 1)} /> : null;
}

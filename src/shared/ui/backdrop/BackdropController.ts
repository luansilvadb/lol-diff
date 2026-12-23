// The champion art behind the whole main window, title bar and sidebar included. A screen asks
// for it through useBackdrop; BackdropHost draws it.
import { Store } from '../../lib/Store.ts';

// stage: sharp, veiled at the edges. atmosphere: blurred and dark, behind dense screens.
export type BackdropIntensity = 'stage' | 'atmosphere';

export interface BackdropArt { championId: string; intensity: BackdropIntensity }

export class BackdropController {
  readonly store = new Store<{ art: BackdropArt | null }>({ art: null });

  // Returns the withdrawal of this request (a no-op once another one replaced it).
  show(art: BackdropArt): () => void {
    this.store.set({ art });
    return () => { if (this.store.get().art === art) this.store.set({ art: null }); };
  }
}

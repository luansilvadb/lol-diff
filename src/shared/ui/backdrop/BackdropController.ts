// The champion art behind the whole main window, title bar and sidebar included. A screen asks
// for it through useBackdrop; BackdropHost draws it.
import { Store } from '../../lib/Store.ts';

// stage: the whole window, veiled at the edges. head: small and dark, beside the head of a dense
// screen. strip: the same, for a lower head.
export type BackdropIntensity = 'stage' | 'head' | 'strip';

export interface BackdropArt { championId: string; intensity: BackdropIntensity }

export class BackdropController {
  readonly store = new Store<{ art: BackdropArt | null }>({ art: null });

  // Returns the withdrawal of this request (a no-op once another one replaced it).
  show(art: BackdropArt): () => void {
    this.store.set({ art });
    return () => { if (this.store.get().art === art) this.store.set({ art: null }); };
  }
}

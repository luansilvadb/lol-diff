// What the player sets on the champion select screen: the draft by hand (no client, or to
// plan ahead), their role (also their position in modes without assigned roles), the origin
// shown and the counter they clicked.
import { ROLES, type Role } from '../../core/data/types.ts';
import { Store } from '../../shared/lib/Store.ts';
import type { ClientService } from '../client/index.ts';
import type { DraftState, Side, Source } from './types.ts';

const empty = () => Array<string | null>(ROLES.length).fill(null);
const put = (list: (string | null)[], i: number, id: string | null) => list.map((x, j) => (j === i ? id : x));
const cleared = () => ({ myTeam: empty(), theirTeam: empty(), myBans: empty(), theirBans: empty(), opponent: null, preview: null });

export class ChampSelectService {
  readonly store = new Store<DraftState>({ ...cleared(), myRole: 'MIDDLE', source: null });
  private selection: number | null = null;
  private chosen = 0;

  constructor(private readonly client: ClientService) {}

  init() {
    this.client.setMyRole(this.store.get().myRole);
    this.client.store.subscribe(() => this.follow());
    this.follow();
  }

  // A champion select starting or ending hands the choice of origin back to the client and
  // forgets the clicked counter and the marked opponent: they belong to that select alone.
  private follow() {
    const selection = this.client.store.get().draft?.gameId ?? null;
    if (selection === this.selection) return;
    this.selection = selection;
    this.store.set({ source: null, preview: null, opponent: null });
  }

  // In champion select the lanes of the allies are deduced again around the role; it changes on
  // screen together with them.
  setRole(role: Role) {
    const apply = () => this.store.set({ myRole: role, opponent: null });
    const deducing = this.client.setMyRole(role);
    const turn = ++this.chosen;
    if (!deducing) apply();
    else void deducing.then(() => { if (turn === this.chosen) apply(); });
  }

  setAlly(i: number, id: string | null) { this.store.set((s) => ({ myTeam: put(s.myTeam, i, id) })); }

  setEnemy(i: number, id: string | null) { this.store.set((s) => ({ theirTeam: put(s.theirTeam, i, id) })); }

  setBan(side: Side, i: number, id: string | null) {
    this.store.set((s) => (side === 'ally' ? { myBans: put(s.myBans, i, id) } : { theirBans: put(s.theirBans, i, id) }));
  }

  setOpponent(id: string | null) { this.store.set({ opponent: id }); }
  setPreview(preview: string | null) { this.store.set({ preview }); }
  setSource(source: Source | null) { this.store.set({ source }); }

  reset() { this.store.set(cleared()); }
}

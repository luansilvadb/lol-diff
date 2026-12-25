// What the Build view is about: the champion, the opponent and the role it was opened for.
import type { Role } from '../../core/data/types.ts';
import { Store } from '../../shared/lib/Store.ts';

export interface BuildTarget { championId: string | null; enemyId: string | null; role: Role | null; enemyIds?: string[] }

export class BuildService {
  readonly store = new Store<{ target: BuildTarget }>({ target: { championId: null, enemyId: null, role: null } });

  setTarget(target: BuildTarget) { this.store.set({ target }); }
}

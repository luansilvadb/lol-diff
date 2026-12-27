// The current view of the main window. Views are named; the app shell renders the one in the
// store (app/ViewSwitch) and features navigate by name.
import { isStage, type Stage } from '../../core/navigation/stages.ts';
import { Store } from './Store.ts';

export type LibraryName = 'champions' | 'items' | 'force';
export type ViewName = Stage | LibraryName | 'history' | 'build' | 'champion' | 'settings';
// The entries of the sidebar; each one gathers several views.
export type SectionName = 'now' | 'history' | 'library' | 'settings';

export function sectionOf(view: ViewName): SectionName {
  if (isStage(view)) return 'now';
  return view === 'history' || view === 'settings' ? view : 'library';
}

// Every screen but Settings needs the database: without one, the preparation screen stands in.
export const needsPreparation = (name: ViewName, hasData: boolean): boolean => !hasData && name !== 'settings';

export interface Route { name: ViewName; params: Record<string, string> }

export class Navigator {
  readonly store = new Store<Route>({ name: 'draft', params: {} });
  // Where the "Now" and Library sections were last left, so the sidebar returns there.
  lastStage: Stage = 'draft';
  lastLibrary: LibraryName = 'champions';

  navigate(name: ViewName, params: Record<string, string> = {}) {
    if (isStage(name)) this.lastStage = name;
    if (name === 'champions' || name === 'items' || name === 'force') this.lastLibrary = name;
    this.store.set({ name, params });
  }

  get current(): Route { return this.store.get(); }
}

// View state kept while navigating away and back (open tabs, filters, sort order).
export class ViewMemory {
  private readonly values = new Map<string, unknown>();

  get<T>(key: string, initial: T): T {
    return this.values.has(key) ? (this.values.get(key) as T) : initial;
  }

  set<T>(key: string, value: T) {
    this.values.set(key, value);
  }
}

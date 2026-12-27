// A database answer as Rust sends it, and a stand-in for Rust that the test drives.
import type { BaseAnswer, DatabaseSituation } from '../../../src/core/data/types.ts';
import type { DatabaseSource } from '../../../src/platform/index.ts';
import { fixture } from '../../helpers.ts';

export function answer(patch: string, name = 'Ahri', revision = 1): BaseAnswer {
  const champion = { id: 'Ahri', key: 103, spells: [], passiveIcon: 'img/passive/Ahri.png' };
  return fixture<BaseAnswer>({
    release: 1, revision, dir: 'C:\\base', meta: { version: patch }, champions: [champion], items: [], runes: null, summoners: [],
    texts: { champions: { Ahri: { name, spells: [] } }, items: {}, runes: {}, summoners: {} },
  });
}

// `detail` tells one situation from another.
export const situation = (detail: string, fetchFailing = false): DatabaseSituation =>
  ({ problem: { cause: 'offline', detail }, fetchFailing });

export function fakeSource(current: () => BaseAnswer | null = () => answer('16.1.1')) {
  const changed: (() => void)[] = [];
  const status: ((s: DatabaseSituation) => void)[] = [];
  const asked: string[] = [];
  const source: DatabaseSource = {
    load: async (lang) => { asked.push(lang); return current(); },
    status: async () => situation('asked'),
    onChanged: async (fn) => { changed.push(fn); return () => {}; },
    onStatus: async (fn) => { status.push(fn); return () => {}; },
    assetUrl: (dir, rel, revision) => `${dir}/${rel}?v=${revision}`,
  };
  return {
    source,
    asked,
    change: () => changed.forEach((fn) => fn()),
    tell: (next: DatabaseSituation) => status.forEach((fn) => fn(next)),
  };
}

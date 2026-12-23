import { describe, expect, it } from 'vitest';
import { poolChoices, togglePool, type PoolChoice } from '../../../src/features/settings/pool';

const champions: PoolChoice[] = [
  { id: 'Ahri', name: 'Ahri', positions: ['MIDDLE'] },
  { id: 'Jinx', name: 'Jinx', positions: ['BOTTOM'] },
  { id: 'Leblanc', name: 'LeBlanc', positions: ['MIDDLE'] },
  { id: 'Chogath', name: 'Cho’Gath', positions: ['TOP'] },
  { id: 'Yone', name: 'Yóne', positions: ['TOP'] },
];
const ids = (list: PoolChoice[]) => list.map((c) => c.id);
const base = { query: '', role: 'MIDDLE' as const, all: false, pool: [] as string[] };

describe('togglePool', () => {
  it('adds a champion to the end of the role and takes it out again', () => {
    const added = togglePool({ MIDDLE: ['Ahri'] }, 'MIDDLE', 'Leblanc');
    expect(added).toEqual({ MIDDLE: ['Ahri', 'Leblanc'] });
    expect(togglePool(added, 'MIDDLE', 'Ahri')).toEqual({ MIDDLE: ['Leblanc'] });
  });

  it('starts a role that was not saved yet without touching the others', () => {
    const pool = { MIDDLE: ['Ahri'] };
    expect(togglePool(pool, 'TOP', 'Yone')).toEqual({ MIDDLE: ['Ahri'], TOP: ['Yone'] });
    expect(pool).toEqual({ MIDDLE: ['Ahri'] });
  });
});

describe('poolChoices', () => {
  it('offers the champions of the role, and those already in its pool', () => {
    expect(ids(poolChoices(champions, base))).toEqual(['Ahri', 'Leblanc']);
    expect(ids(poolChoices(champions, { ...base, pool: ['Jinx'] }))).toEqual(['Ahri', 'Jinx', 'Leblanc']);
  });

  it('offers everyone when asked', () => {
    expect(poolChoices(champions, { ...base, all: true })).toHaveLength(champions.length);
  });

  it('searches every champion, ignoring case and accents', () => {
    expect(ids(poolChoices(champions, { ...base, query: ' yone ' }))).toEqual(['Yone']);
    expect(ids(poolChoices(champions, { ...base, query: 'BLANC' }))).toEqual(['Leblanc']);
    expect(ids(poolChoices(champions, { ...base, query: 'chog' }))).toEqual(['Chogath']);
    expect(poolChoices(champions, { ...base, query: 'zzz' })).toEqual([]);
  });
});

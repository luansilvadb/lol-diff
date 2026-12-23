import { describe, expect, it } from 'vitest';
import { sampleGame } from '../../../src/features/settings/sampleMatch';
import { loadDatabase } from '../../helpers';

describe('sampleGame', () => {
  it('has the player of the simulated match with items and gold to show', () => {
    const game = sampleGame(loadDatabase());
    expect(game?.me.championId).toBeTruthy();
    expect(game?.me.level).toBeGreaterThanOrEqual(11);
    expect(game?.me.items.length).toBeGreaterThanOrEqual(2);
    expect(game?.enemies).toHaveLength(5);
  });
});

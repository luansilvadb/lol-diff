// The lane opponent of the Match view: always as the last poll has them, while the build stays the
// one worked out before.
import { test, vi } from 'vitest';
import assert from 'node:assert';
import { createElement } from 'react';
import type { LivePlayer, PlayingGame } from '../../../src/core/live/types.ts';
import type { MatchRequest } from '../../../src/core/recommendation/generatedTypes.ts';
import { EngineService } from '../../../src/features/builds/index.ts';
import { DatabaseService } from '../../../src/features/database/index.ts';
import { OpponentCard } from '../../../src/features/liveGame/components/summary/OpponentCard.tsx';
import { useLiveMatch } from '../../../src/features/liveGame/hooks/useLiveMatch.ts';
import { sampleGame } from '../../../src/features/settings/sampleMatch.ts';
import { ServiceRegistry } from '../../../src/shared/hooks/services.tsx';
import { I18nService } from '../../../src/shared/i18n/I18nService.ts';
import { Translator } from '../../../src/shared/i18n/Translator.ts';
import { Store } from '../../../src/shared/lib/Store.ts';
import { fixture, loadDatabase } from '../../helpers.ts';
import { renderHook } from '../../renderHook.ts';
import { answered, fakeEngine, WHOLE } from '../builds/fakeEngine.ts';
import { data, draw, kitOf, words, workedOut } from '../builds/stages.ts';

const start = sampleGame(loadDatabase())!;
const them = start.enemies[0];
const died: Partial<LivePlayer> = { dead: true, respawn: 23, scores: { ...them.scores, deaths: them.scores.deaths + 1, creepScore: 187 } };

const { build } = kitOf('Ahri', 'MIDDLE', workedOut(1));
const answer = { role: 'MIDDLE', opponent: 0, owned: [], build, fullIds: build.order, steps: [], situational: [], items: WHOLE };

async function watching() {
  const { engine, source } = fakeEngine();
  source.match.mockImplementation(async () => answered(answer));
  const registry = new ServiceRegistry();
  registry.add(EngineService, engine);
  registry.add(DatabaseService, fixture<DatabaseService>({ store: new Store({ data }) }));
  registry.add(I18nService, new I18nService()).store.set({ translator: new Translator('pt-BR') });
  let game: PlayingGame = start;
  const hook = await renderHook(() => useLiveMatch(game, false), registry);
  return {
    source,
    shown: () => hook.current!,
    // What is read in the card.
    card: () => words(draw(registry, createElement(OpponentCard, { game: hook.current!.game, opp: hook.current!.opp, onOpen: () => {} }))),
    // The next poll of the match, with something of the opponent, or of the match, changed.
    poll: (enemy: Partial<LivePlayer>, more: Partial<PlayingGame> = {}) => {
      game = { ...game, ...more, enemies: game.enemies.map((one) => (one.name === them.name ? { ...one, ...enemy } : one)) };
      return hook.rerender();
    },
  };
}

test('the opponent dies and farms with nothing else changed: the card says so, and no build is asked for', async () => {
  const { source, shown, card, poll } = await watching();
  const before = shown().data;
  assert.deepStrictEqual([shown().opp?.dead, card().includes('187')], [false, false]);

  await poll(died);

  const read = card();
  assert.deepStrictEqual(['Morto, volta em', '23 s', '187'].filter((text) => !read.includes(text)), [], read.join(' | '));
  assert.deepStrictEqual([source.match.mock.calls.length, shown().data], [1, before]);
});

test('time passes and the opponent dies: the build is still the one of the gold it was worked out with', async () => {
  const { source, shown, poll } = await watching();
  const me = { ...start.me, gold: Math.floor(start.me.gold / 100) * 100 + 99 };

  await poll(died, { gameTime: start.gameTime + 2, me });

  assert.deepStrictEqual([shown().opp?.dead, shown().opp?.scores.creepScore], [true, 187]);
  const golds = source.match.mock.calls.map(([request]) => (request as MatchRequest).buildGold);
  assert.deepStrictEqual(golds, [start.me.gold, start.me.gold]);
});

test('without an answer of the engine the opponent is still the one of the last poll', async () => {
  const { source, shown, poll } = await watching();
  const silent = vi.spyOn(console, 'error').mockImplementation(() => {});
  source.match.mockRejectedValue(new Error('no engine'));

  await poll(died, { gameTime: start.gameTime + 2 });

  assert.deepStrictEqual([shown().found.failed, shown().opp?.dead, shown().opp?.respawn], [true, true, 23]);
  silent.mockRestore();
});

// The app's services around a running match, as app/services.ts wires them, with the game, the
// client and the engine faked. The test mocks the platform: the game it serves is `game.read`.
import * as demo from '../../../src/core/demo/index.ts';
import type { GameMode } from '../../../src/core/lcu/types.ts';
import type { MatchRequest, Progress } from '../../../src/core/recommendation/generatedTypes.ts';
import { EngineService } from '../../../src/features/builds/EngineService.ts';
import type { ClientService } from '../../../src/features/client/index.ts';
import type { DatabaseService, GameData } from '../../../src/features/database/index.ts';
import { LiveGameService } from '../../../src/features/liveGame/LiveGameService.ts';
import { MatchHistoryService } from '../../../src/features/matchHistory/MatchHistoryService.ts';
import type { SettingsService } from '../../../src/features/settings/index.ts';
import { OverlayService } from '../../../src/features/widget/OverlayService.ts';
import { Store } from '../../../src/shared/lib/Store.ts';
import { fixture, nodeStorage, tempDir } from '../../helpers.ts';
import { answer, db, item, questionOf, ranked } from '../../core/history/moments/games.ts';

const ORDER = ["Luden's Echo", "Sorcerer's Shoes", "Rabadon's Deathcap", "Zhonya's Hourglass", 'Void Staff', 'Shadowflame'].map(item);
const lasting = (id: number) => ['legendary', 'boots', 'boots-upgrade'].includes(db.itemById[id]?.category);

type Question = Pick<MatchRequest, 'me' | 'allies' | 'enemies' | 'buildGold' | 'minute'>;

// An engine whose answer depends on the whole question: items, gold and the lane opponent. It
// serves to tell a question asked again from the one first asked.
export function fakeAnswer(request: Question) {
  const armored = request.enemies.filter((e) => e.items.filter(lasting).length >= 3).length >= 3;
  const order = armored ? [...ORDER].reverse() : ORDER;
  const next = order.find((id) => !request.me.items.includes(id)) ?? order[0];
  const asked = questionOf({ ...request, gameTime: request.minute * 60 } as unknown as Parameters<typeof questionOf>[0], order);
  return answer(order, next, Math.max(0, db.itemById[next].gold.total - request.buildGold), asked);
}

export async function matchApp(game: { read: () => Promise<unknown> }, mode: GameMode = ranked) {
  const storage = nodeStorage(tempDir());
  const phases: ((phase: string) => void)[] = [];
  const eog = { gameId: 555, gameLength: 2400, teams: [{ isPlayerTeam: true, isWinningTeam: true }] };
  const client = fixture<ClientService & { phase: string }>({
    onPhase: (fn: (phase: string) => void) => phases.push(fn), mode, roster: demo.roster(), phase: 'None', supported: true,
    connected: false, mastery: {}, pickable: [], lcu: { get: async (path: string) => (path.includes('end-of-game') ? eog : null) },
  });
  const finishedBoots = new Set(db.items.filter((i) => i.category.startsWith('boots')).map((i) => i.id));
  const data = fixture<GameData>({ db, finishedBoots, release: 7, revision: 1, version: 1, champ: (id: string) => db.byId[id] });
  const database = fixture<DatabaseService>({ data, store: new Store({ data }) });
  const settings = fixture<SettingsService>({
    value: { language: 'en', pool: {}, counterOverrides: {}, overlay: { enabled: true, opacity: 1, scale: 1, toggleKey: 'F8', bounds: null } },
  });
  const asked: MatchRequest[] = [];
  const history = new MatchHistoryService(storage, client, database);
  const engine = new EngineService(fixture({
    match: async (request: MatchRequest, items: Progress) => {
      if (items === 'items') asked.push(structuredClone(request));
      const told = fakeAnswer(request);
      // What is there at once is something else, which the file must not take for the answer.
      const fullIds = items === 'quick' ? told.fullIds.slice(0, 1) : told.fullIds;
      return { release: 7, revision: 1, answer: { ...told, fullIds, items: { ...told.items, progress: items } } };
    },
  }), database, settings, client, history);
  const live = new LiveGameService(database, client, history, { live: false, roster: null });
  engine.onMatch = (input, told, pages) => live.advised(input, told, pages);
  await history.useProfile('profiles/a', 'me-puuid');
  await new OverlayService(settings, live, engine, database).init();
  const phase = (name: string) => { Object.assign(client, { phase: name }); phases.forEach((fn) => fn(name)); };
  return { storage, history, live, engine, asked, phase };
}

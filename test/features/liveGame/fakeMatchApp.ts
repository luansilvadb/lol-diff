// The app's services around a running match, as app/services.ts wires them, with the game, the
// client and the engine faked. The test mocks the platform: the game it serves is `game.read`.
import * as demo from '../../../src/core/demo/index.ts';
import type { GameMode } from '../../../src/core/lcu/types.ts';
import type { MatchRequest } from '../../../src/core/recommendation/generatedTypes.ts';
import { EngineService } from '../../../src/features/builds/EngineService.ts';
import type { ClientService } from '../../../src/features/client/index.ts';
import type { DatabaseService, GameData } from '../../../src/features/database/index.ts';
import { LiveGameService } from '../../../src/features/liveGame/LiveGameService.ts';
import { MatchHistoryService } from '../../../src/features/matchHistory/MatchHistoryService.ts';
import type { SettingsService } from '../../../src/features/settings/index.ts';
import { OverlayService } from '../../../src/features/widget/OverlayService.ts';
import { Store } from '../../../src/shared/lib/Store.ts';
import { fixture, nodeStorage, tempDir } from '../../helpers.ts';
import { answer, db, item, ranked } from '../../core/history/moments/games.ts';

const ORDER = ["Luden's Echo", "Sorcerer's Shoes", "Rabadon's Deathcap", "Zhonya's Hourglass", 'Void Staff', 'Shadowflame'].map(item);
const lasting = (id: number) => ['legendary', 'boots', 'boots-upgrade'].includes(db.itemById[id]?.category);

// An engine whose answer depends on the whole question: items, gold, the lane opponent and the
// history learned from. It serves to tell a question asked again from the one first asked.
export function fakeAnswer(request: Pick<MatchRequest, 'me' | 'enemies' | 'buildGold'>, learned: { items: number[] }[]) {
  const liked = learned[0]?.items[0];
  const armored = request.enemies.filter((e) => e.items.filter(lasting).length >= 3).length >= 3;
  let order = liked ? [liked, ...ORDER.filter((id) => id !== liked)] : ORDER;
  if (armored) order = [...order].reverse();
  const next = order.find((id) => !request.me.items.includes(id)) ?? order[0];
  return answer(order, next, Math.max(0, db.itemById[next].gold.total - request.buildGold));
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
  const uploads: { items: number[] }[][] = [];
  const history = new MatchHistoryService(storage, client, database);
  const engine = new EngineService(fixture({
    history: async ({ entries }: { entries: { items: number[] }[] }) => uploads.push(entries),
    match: async (request: MatchRequest) => {
      asked.push(structuredClone(request));
      return { release: 7, revision: 1, answer: fakeAnswer(request, uploads[request.history - 1] ?? []) };
    },
  }), database, settings, client, history);
  const live = new LiveGameService(database, client, history, { live: false, roster: null });
  engine.onMatch = (input, told, pages) => live.advised(input, told, pages);
  await history.useProfile('profiles/a', 'me-puuid');
  await new OverlayService(settings, live, engine, database).init();
  const phase = (name: string) => { Object.assign(client, { phase: name }); phases.forEach((fn) => fn(name)); };
  return { storage, history, live, engine, asked, phase };
}

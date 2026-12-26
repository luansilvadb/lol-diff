// The account's history: matches the app recorded (with purchase timelines) and every game
// from the client's match history, cached per profile. The engine learns from both. It also tells
// which match has just ended, until the client lists it.
import * as demo from '../../core/demo/index.ts';
import { History } from '../../core/history/History.ts';
import { MomentFiles } from '../../core/history/moments/MomentFiles.ts';
import type { HistoryEntry, LearningEntry } from '../../core/history/types.ts';
import { analyzeGames, type Analysis } from '../../core/matches/analyzeGames.ts';
import { matchDetail, PlayerLookup, syncMatches } from '../../core/matches/clientHistory.ts';
import { learningHistory } from '../../core/matches/learningEntries.ts';
import { MatchStore } from '../../core/matches/MatchStore.ts';
import type { CompactGame, PlayerProfile } from '../../core/matches/types.ts';
import type { Storage } from '../../core/shared/storage.ts';
import { Store } from '../../shared/lib/Store.ts';
import type { ClientService } from '../client/index.ts';
import type { DatabaseService } from '../database/index.ts';
import { ownData, type EndedMatch } from './endedMatch.ts';
import { accountRows } from './matchList.ts';
import { MatchWait } from './MatchWait.ts';

export interface MatchesState { games: CompactGame[]; analysis: Analysis | null; lastSync: string | null; syncing: boolean }
export interface PlayerSheetData extends PlayerProfile { analysis: Analysis }

export class MatchHistoryService {
  readonly store = new Store<{ history: HistoryEntry[]; matches: MatchesState; ended: EndedMatch | null }>({
    history: [], matches: { games: [], analysis: null, lastSync: null, syncing: false }, ended: null,
  });
  private readonly wait: MatchWait;
  private readonly history: History;
  // The moments of the latest matches, one file each: deleted along with their entries.
  readonly moments: MomentFiles;
  private readonly matches: MatchStore;
  private readonly players = new PlayerLookup();
  private puuid: string | null = null;
  // The account's profile folder, where its files are; null before there is an account.
  folder: string | null = null;
  private learned: { db: object | null; entries: LearningEntry[] } | null = null;

  constructor(storage: Storage, private readonly client: ClientService, private readonly database: DatabaseService) {
    this.history = new History(storage);
    this.moments = new MomentFiles(storage);
    this.matches = new MatchStore(storage);
    this.wait = new MatchWait(client, {
      refresh: () => { void this.refresh(); },
      arrived: (ended) => !!ownData(ended, accountRows(this.matches.list(), this.puuid), this.history.list()).row,
      changed: (ended) => this.store.set({ ended }),
    });
    client.onPhase((phase) => this.wait.onPhase(phase));
  }

  // Switches to the account's profile folder; a history saved before profiles existed moves
  // to the first profile.
  async useProfile(dir: string, puuid: string) {
    // Another account's match is not the one this account is waiting for.
    if (this.puuid && this.puuid !== puuid) this.wait.clear();
    this.puuid = puuid;
    this.folder = dir;
    await this.history.use(dir, '');
    this.moments.use(dir);
    await this.matches.use(dir);
    this.publish();
  }

  private publish(syncing = this.store.get().matches.syncing) {
    this.learned = null;
    const games = this.matches.list();
    this.store.set({
      history: this.history.list(),
      matches: { games: [...games], analysis: this.puuid ? analyzeGames(games, this.puuid) : null, lastSync: this.matches.lastSync, syncing },
    });
    this.wait.settle();
  }

  // Everything the engine learns from: the app's own records plus the client's history. The same
  // list until one of them or the database changes: what is asked of the engine is kept by it.
  learnFrom(): LearningEntry[] {
    const data = this.database.data;
    if (!this.learned || this.learned.db !== data) {
      const entries = data && this.puuid ? learningHistory(data.db, this.history.list(), this.matches.list(), this.puuid) : [...this.history.list()];
      this.learned = { db: data, entries };
    }
    return this.learned.entries;
  }

  async refresh({ deep = false } = {}) {
    const db = this.database.data;
    if (!this.puuid || !db || this.store.get().matches.syncing || !this.client.connected) return;
    this.publish(true);
    try { await syncMatches(this.client.lcu, db.db, this.matches, this.puuid, { deep }); } catch (e) { console.error('[matches]', e); }
    this.publish(false);
  }

  async detail(id: number): Promise<CompactGame | null> {
    const db = this.database.data;
    if (!db) return null;
    const game = await matchDetail(this.client.connected ? this.client.lcu : null, db.db, this.matches, id);
    this.publish();
    return game;
  }

  // Any player's profile; players of the simulated match have invented ones.
  async player(puuid: string): Promise<PlayerSheetData> {
    const db = this.database.data;
    if (!db) throw new Error('No database');
    const data = demo.isDemoPuuid(puuid) ? demo.player(db.db, puuid) : await this.connectedPlayer(puuid);
    if (!data) throw new Error('Unknown player');
    return { ...data, analysis: analyzeGames(data.games, puuid) };
  }

  private connectedPlayer(puuid: string) {
    const db = this.database.data;
    if (!this.client.connected || !db) throw new Error('LCU not connected');
    return this.players.fetch(this.client.lcu, db.db, puuid);
  }

  record(entry: HistoryEntry) {
    if (!this.history.add(entry)) return;
    this.wait.recorded(entry.id);
    this.publish();
  }
  remove(id: string) { this.history.remove(id); void this.moments.remove(id); this.publish(); }
  clear() { this.history.clear(); void this.moments.clear(); this.publish(); }
}

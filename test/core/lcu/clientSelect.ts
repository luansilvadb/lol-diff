// A ranked champion select as the League client sends it: every pick is an action of its seat, open
// until it is confirmed, and in its turn a seat already holds the champion it points at. My team has
// the cells 0 to 4.
import type { Db } from '../../../src/core/data/types.ts';

export const TURNS = [[0], [5, 6], [1, 2], [7, 8], [3, 4], [9]];
const LANES = ['top', 'jungle', 'middle', 'bottom', 'utility'];

interface Seat { championId: number; championPickIntent: number; completed: boolean }

export class ClientSelect {
  private readonly seats: Seat[] = Array.from({ length: 10 }, () => ({ championId: 0, championPickIntent: 0, completed: false }));

  constructor(private readonly db: Db, private readonly me: number) {}

  private key(champion: string) { return Number(this.db.byId[champion].key); }

  // Before their turn, which only my own team is told of.
  intend(cell: number, champion: string) { this.seats[cell].championPickIntent = this.key(champion); }

  // In their turn.
  point(cell: number, champion: string) { this.seats[cell].championId = this.key(champion); }

  confirm(cell: number, champion: string) { Object.assign(this.seats[cell], { championId: this.key(champion), championPickIntent: 0, completed: true }); }

  trade(one: number, other: number) {
    const [a, b] = [this.seats[one], this.seats[other]];
    [a.championId, b.championId] = [b.championId, a.championId];
  }

  session() {
    const pick = (cell: number) => ({
      id: cell, actorCellId: cell, type: 'pick', isAllyAction: cell < 5, championId: this.seats[cell].championId, completed: this.seats[cell].completed,
    });
    const member = (cell: number) => {
      const { championId, championPickIntent } = this.seats[cell];
      const mine = cell < 5;
      return { cellId: cell, championId, championPickIntent: mine ? championPickIntent : 0, assignedPosition: mine ? LANES[cell] : '', spell1Id: 4, spell2Id: 14 };
    };
    return {
      gameId: 1, localPlayerCellId: this.me, timer: { phase: 'BAN_PICK' }, actions: TURNS.map((turn) => turn.map(pick)),
      myTeam: [0, 1, 2, 3, 4].map(member), theirTeam: [5, 6, 7, 8, 9].map(member),
    };
  }
}

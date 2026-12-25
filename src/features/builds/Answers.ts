// Answers already given, by what was asked: the same question is not asked twice, not even while
// its answer is on the way. A failed one is asked again.

const KEPT = 64;
const HANDED = 8;

// Set on an answer worked out without the client's rune pages because reading them failed: it
// serves the screen that asked, and is not kept, so the next one tries the client again.
export interface Unread { pagesUnread?: boolean }

// Sets `key` as the newest of the map and drops the oldest one past `size`.
function latest(map: Map<string, unknown>, key: string, value: unknown, size: number) {
  map.delete(key);
  map.set(key, value);
  if (map.size > size) map.delete(map.keys().next().value as string);
}

export class Answers {
  private readonly given = new Map<string, unknown>();
  private readonly coming = new Map<string, Promise<unknown>>();
  private readonly handed = new Map<string, unknown>();

  peek<T>(key: string): T | undefined {
    return this.given.get(key) as T | undefined;
  }

  // Worked out ahead of a screen about to show it, whole or still partial: the screen draws it in
  // its first frame and, unless it is also kept, asks for itself. By question, so that one prepared
  // late does not take the place of a newer one. A screen also leaves here, by a name of its own,
  // what it shows, for a window opened from it.
  hand(key: string, answer: unknown) {
    latest(this.handed, key, answer, HANDED);
  }

  handedTo<T>(key: string): T | undefined {
    return this.handed.get(key) as T | undefined;
  }

  keep(key: string, answer: unknown) {
    if ((answer as Unread | null | undefined)?.pagesUnread) return;
    // A match asks again for every change of gold: only the latest are worth keeping.
    latest(this.given, key, answer, KEPT);
  }

  ask<T>(key: string, run: () => Promise<T>): Promise<T> {
    if (this.given.has(key)) return Promise.resolve(this.given.get(key) as T);
    const asked = this.coming.get(key);
    if (asked) return asked as Promise<T>;
    const answer = run().then((value) => { this.keep(key, value); return value; }).finally(() => this.coming.delete(key));
    this.coming.set(key, answer);
    return answer;
  }
}

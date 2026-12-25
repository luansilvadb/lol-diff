// Answers already given, by what was asked: the same question is not asked twice, not even while
// its answer is on the way. A failed one is asked again.

const KEPT = 64;

export class Answers {
  private readonly given = new Map<string, unknown>();
  private readonly coming = new Map<string, Promise<unknown>>();

  peek<T>(key: string): T | undefined {
    return this.given.get(key) as T | undefined;
  }

  keep(key: string, answer: unknown) {
    this.given.delete(key);
    this.given.set(key, answer);
    // A match asks again for every change of gold: only the latest are worth keeping.
    if (this.given.size > KEPT) this.given.delete(this.given.keys().next().value as string);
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

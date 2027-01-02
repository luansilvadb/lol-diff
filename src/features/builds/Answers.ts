// Answers of the engine, by what was asked: the same question is not asked twice, not even while its
// answer is on the way, and a screen mounted again has its answer on the first render. A failed one
// is asked again.

const KEPT = 64;

export class Answers {
  private readonly given = new Map<string, unknown>();
  private readonly coming = new Map<string, Promise<unknown>>();

  peek<T>(key: string): T | undefined {
    return this.given.get(key) as T | undefined;
  }

  // The newest last; a match asks at every poll, and only the latest are worth keeping.
  private keep(key: string, answer: unknown) {
    this.given.delete(key);
    this.given.set(key, answer);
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

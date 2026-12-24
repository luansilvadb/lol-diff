// Temporary. Writes one JSON line per case: the function, the database, the arguments and the
// TypeScript answer exactly as JSON.stringify writes it (or the error it threw).
import fs from 'node:fs';

export class Recorder {
  readonly counts = new Map<string, number>();
  private readonly file: number;
  private readonly db: string;
  private buffer: string[] = [];

  constructor(path: string, db: string) {
    this.file = fs.openSync(path, 'w');
    this.db = db;
  }

  // loose: the arguments carry fields Rust ignores, so they do not round-trip.
  add<T>(fn: string, args: unknown, call: () => T, loose = false): T | null {
    const head = `{"fn":"${fn}","db":"${this.db}",${loose ? '"loose":true,' : ''}"args":${JSON.stringify(args)}`;
    let result: T | null = null;
    let line: string;
    try {
      result = call();
      line = `${head},"ok":${result === undefined ? 'null' : JSON.stringify(result)}}`;
    } catch (error) {
      line = `${head},"err":${JSON.stringify(error instanceof Error ? error.message : String(error))}}`;
    }
    this.counts.set(fn, (this.counts.get(fn) ?? 0) + 1);
    this.buffer.push(line);
    if (this.buffer.length >= 500) this.flush();
    return result;
  }

  private flush() {
    if (this.buffer.length) fs.writeSync(this.file, `${this.buffer.join('\n')}\n`);
    this.buffer = [];
  }

  close() {
    this.flush();
    fs.closeSync(this.file);
  }
}

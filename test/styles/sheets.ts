// The style sheets of the app, read as text.
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const src = join(import.meta.dirname, '..', '..', 'src');

export interface Sheet { name: string; css: string }

// Without comments, which may name a colour or a size.
export const sheets: Sheet[] = readdirSync(src, { recursive: true, encoding: 'utf8' })
  .filter((file) => file.endsWith('.css'))
  .map((file) => ({ name: file.replaceAll('\\', '/'), css: readFileSync(join(src, file), 'utf8').replace(/\/\*[\s\S]*?\*\//g, '') }));

export const sheet = (name: string) => sheets.find((s) => s.name === name) as Sheet;

// The public page (pages/) is published beside the game data by the data robot's workflow: what it
// cites must be there, it points nowhere else than itself and GitHub, and its notice is the app's.
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'vitest';
import assert from 'node:assert';
import { SCHEMA } from '../../src/core/data/generatedTypes.ts';
import ptBR from '../../src/lang/pt-BR.json';

const pages = join(import.meta.dirname, '../../pages');
const read = (file: string) => readFileSync(join(pages, file), 'utf8');
const files = readdirSync(pages, { recursive: true, encoding: 'utf8' }).map((file) => file.replaceAll('\\', '/'));

// The page's own published address (the share image needs it in full) and the project's repository.
const OWN = 'https://luansilvadb.github.io/lol-diff/';
const GITHUB = 'https://github.com/luansilvadb/lol-diff';
// Not in pages/: the robot serves it, in the folder of the database format the app reads now.
const DATA = `v${SCHEMA}/index.json`;

// Attributes and calls that name a file, and any full address written anywhere.
const CITATIONS = [
  /\b(?:href|src|srcset)="([^"]*)"/g,
  /\burl\(\s*['"]?([^'")]+)/g,
  /\bfetch\(\s*['"`]([^'"`]+)/g,
  /((?:https?:)?\/\/[^\s"'`()<>]+)/g,
];
const cited = files.filter((file) => /\.(html|css|js)$/.test(file)).flatMap((file) => {
  const text = read(file);
  return CITATIONS.flatMap((pattern) => [...text.matchAll(pattern)])
    .flatMap(([, value]) => value.split(','))
    .map((part) => ({ file, address: part.trim().split(/\s+/)[0] }));
});

const isFull = (address: string) => /^([a-z]+:|\/\/)/i.test(address);
const isGitHub = (address: string) => address === GITHUB || address.startsWith(`${GITHUB}/`);

test('nothing points outside the page and GitHub', () => {
  const outside = cited.filter(({ address }) => isFull(address) && !isGitHub(address) && !address.startsWith(OWN));

  assert.deepStrictEqual(outside, []);
});

test('every file the page cites is there', () => {
  const missing = cited
    .map(({ file, address }) => ({ file, name: address.startsWith(OWN) ? address.slice(OWN.length) || 'index.html' : address }))
    .filter(({ name }) => !isFull(name) && name !== DATA && !files.includes(name));

  assert.ok(cited.some(({ address }) => address === DATA), DATA);
  assert.deepStrictEqual(missing, []);
});

test('the legal notice is the app\'s', () => {
  const notice = read('index.html').match(/<footer>\s*<p>([\s\S]*?)<\/p>\s*<\/footer>/)?.[1];

  assert.strictEqual(notice, ptBR['settings.disclaimer']);
});

// The workflow copies pages/ into the published tree: v*/ and robot/ belong to the data, and hidden
// files are never uploaded, so they would look like a change in every run.
test('the page keeps clear of the published data', () => {
  assert.deepStrictEqual(files.filter((file) => /^(v\d[^/]*|robot)(\/|$)|(^|\/)\./.test(file)), []);
});

// The files `npm run make-icon` writes to src-tauri/icons. Windows takes one image of icon.ico for
// each place (title bar, taskbar, shortcut, Explorer), so a missing size is shown as a scaled one.
import fs from 'node:fs';
import path from 'node:path';
import { test } from 'vitest';
import assert from 'node:assert';

const read = (name: string) => fs.readFileSync(path.join(import.meta.dirname, '../../src-tauri/icons', name));

// Width and height from the IHDR chunk, which always follows the 8-byte signature.
function pngSize(png: Buffer) {
  assert.strictEqual(png.toString('latin1', 1, 4), 'PNG');
  return [png.readUInt32BE(16), png.readUInt32BE(20)];
}

function icoImages(ico: Buffer) {
  assert.deepStrictEqual([ico.readUInt16LE(0), ico.readUInt16LE(2)], [0, 1]);
  return Array.from({ length: ico.readUInt16LE(4) }, (_, i) => {
    const entry = 6 + 16 * i;
    const start = ico.readUInt32LE(entry + 12);
    return { size: ico.readUInt8(entry) || 256, data: ico.subarray(start, start + ico.readUInt32LE(entry + 8)) };
  });
}

test('icon.ico holds every size Windows asks for, 32 px first', () => {
  const sizes = icoImages(read('icon.ico')).map((image) => image.size);

  assert.deepStrictEqual(sizes, [32, 16, 20, 24, 40, 48, 64, 256]);
});

test('each image of icon.ico has the size its entry declares', () => {
  for (const { size, data } of icoImages(read('icon.ico'))) {
    if (size === 256) assert.deepStrictEqual(pngSize(data), [256, 256]);
    // A bitmap header: the height counts the colour rows and the mask rows.
    else assert.deepStrictEqual([data.readInt32LE(4), data.readInt32LE(8), data.readUInt16LE(14)], [size, 2 * size, 32]);
  }
});

test('the PNG icons have the size their names say', () => {
  const files = { '32x32.png': 32, '128x128.png': 128, '128x128@2x.png': 256, 'icon.png': 512 };
  for (const [name, size] of Object.entries(files)) {
    assert.deepStrictEqual(pngSize(read(name)), [size, size], name);
  }
});

// A token's value; one written by its channels, rgb(var(--ink)), is given as #rrggbb too.
function tokenColour(tokens: string, name: string): string {
  const value = tokens.match(new RegExp(`--${name}: ([^;]+);`))?.[1] ?? '';
  const channels = value.match(/^rgb\(var\(--(\w+)\)\)$/)?.[1];
  if (!channels) return value;
  return `#${tokenColour(tokens, channels).split(' ').map((n) => Number(n).toString(16).padStart(2, '0')).join('')}`;
}

test('the icon has the colours of the window', () => {
  const root = path.join(import.meta.dirname, '../..');
  const tokens = fs.readFileSync(path.join(root, 'src/styles/tokens.css'), 'utf8');
  const colours = [...fs.readFileSync(path.join(root, 'scripts/make-icon.ps1'), 'utf8').matchAll(/'([a-z0-9-]+)' += '(#[0-9a-f]{6})'/g)];

  assert.strictEqual(colours.length, 3);
  for (const [, name, value] of colours) assert.strictEqual(tokenColour(tokens, name), value, name);
});

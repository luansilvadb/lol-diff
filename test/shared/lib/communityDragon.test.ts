// The addresses of the images, and the CSP that has to let them in.
import { readFileSync } from 'node:fs';
import { test } from 'vitest';
import assert from 'node:assert';
import { champArtUrls, profileIconUrls } from '../../../src/shared/lib/communityDragon.ts';

const LATEST = 'https://raw.communitydragon.org/latest';
const CLIENT = `${LATEST}/plugins/rcp-be-lol-game-data/global/default`;
const art = (name: string) => ['centered', 'uncentered'].map((frame) => `${CLIENT}/assets/characters/${name}_splash_${frame}_0.jpg`);

test('the centred art comes first, the splash after it, under the id in lower case', () => {
  assert.deepStrictEqual(champArtUrls('Ahri'), art('ahri/skins/base/images/ahri'));
  assert.deepStrictEqual(champArtUrls('AurelionSol'), art('aurelionsol/skins/base/images/aurelionsol'));
  assert.deepStrictEqual(champArtUrls('Fiddlesticks'), art('fiddlesticks/skins/base/images/fiddlesticks'));
});

test('Hwei and Xin Zhao are filed under other names', () => {
  assert.deepStrictEqual(champArtUrls('Hwei'), art('hwei/skins/skin0/images/hwei'));
  assert.deepStrictEqual(champArtUrls('XinZhao'), art('xinzhao/skins/base/images/xinzhaorework'));
});

test('a profile icon has the client copy first and the game file after it', () => {
  assert.deepStrictEqual(profileIconUrls(29), [`${CLIENT}/v1/profile-icons/29.jpg`, `${LATEST}/game/assets/ux/summonericons/profileicon29.png`]);
});

test('the CSP allows the host of every image and no other', () => {
  const conf = JSON.parse(readFileSync(new URL('../../../src-tauri/tauri.conf.json', import.meta.url), 'utf8'));
  const sources = /img-src ([^;]+)/.exec(conf.app.security.csp)![1]!.split(' ');
  const hosts = [...champArtUrls('Ahri'), ...profileIconUrls(29)].map((url) => new URL(url).origin);
  assert.deepStrictEqual(sources.filter((source) => source.startsWith('https://')), [...new Set(hosts)]);
});

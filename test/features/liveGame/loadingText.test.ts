// The loading screen's short texts.
import { test } from 'vitest';
import assert from 'node:assert';
import { gist, headlineTip, lowerFirst, rankName, sentences, shortBrief, splitTip } from '../../../src/features/liveGame/loadingText.ts';
import { ALLY_RULES, type AllyTip } from '../../../src/core/engine/team/allyTips.ts';
import en from '../../../src/lang/en.json';
import pt from '../../../src/lang/pt-BR.json';

const say = (key: string) => (pt as Record<string, string>)[key] ?? key;
const LANGS: Record<string, Record<string, string>> = { 'pt-BR': pt, en };

test('dashes become sentences', () => {
  assert.strictEqual(sentences('Play around X — reach them first.'), 'Play around X. Reach them first.');
  assert.strictEqual(sentences('one line'), 'One line.');
  assert.strictEqual(lowerFirst('Pick-offs'), 'pick-offs');
});

test('a tip splits into title and what to do', () => {
  assert.deepStrictEqual(splitTip('X ganks well — keep the wave near', 'With X'), { title: 'X ganks well', body: 'Keep the wave near.' });
  assert.deepStrictEqual(splitTip('Stay close', 'With X'), { title: 'With X', body: 'Stay close.' });
});

test('a tip splits at the first colon or sentence end, never at the dot of a name', () => {
  assert.deepStrictEqual(splitTip('Lee Sin ganka bem: mantenha a wave perto.', 'Com Lee Sin'), { title: 'Lee Sin ganka bem', body: 'Mantenha a wave perto.' });
  assert.deepStrictEqual(splitTip('Fique perto de Dr. Mundo. Com os escudos, lute.', 'x'), { title: 'Fique perto de Dr. Mundo', body: 'Com os escudos, lute.' });
  assert.deepStrictEqual(splitTip('Só faça engage com Dr. Mundo por perto.', 'Com Dr. Mundo'), { title: 'Com Dr. Mundo', body: 'Só faça engage com Dr. Mundo por perto.' });
});

test('every tip of both language files gets a title and a body', () => {
  for (const [lang, dict] of Object.entries(LANGS)) {
    const keys = Object.keys(dict).filter((k) => k.startsWith('tip.'));
    assert.ok(keys.length > 0);
    for (const key of keys) {
      const { title, body } = splitTip(dict[key].replaceAll('{champ}', 'Dr. Mundo'), 'Com Dr. Mundo');
      assert.ok(title.trim() && body.trim(), `${lang} ${key}`);
      assert.ok(!title.endsWith('Dr') && !body.startsWith('Mundo'), `${lang} ${key}: ${title} | ${body}`);
      // A tip with a second thought has a headline of its own, not the "With X" one.
      if (/: |[^r]\. /.test(dict[key])) assert.notStrictEqual(title, 'Com Dr. Mundo', `${lang} ${key}`);
    }
  }
});

test('a real class brief is named in the short line, in both languages', () => {
  for (const [lang, dict] of Object.entries(LANGS)) {
    for (const key of Object.keys(dict).filter((k) => k.startsWith('brief.class.') && !k.endsWith('.OTHER'))) {
      const short = dict[key.replace('brief.class.', 'loading.class.')];
      assert.strictEqual(shortBrief({ key, traits: [] }, (k) => dict[k]), `${dict[key].split(':')[0]}. ${short}`, `${lang} ${key}`);
    }
  }
});

test('a keystone warning keeps its first clause', () => {
  assert.strictEqual(gist('o burst dispara no terceiro acerto — recue antes; guarde o escudo.'), 'O burst dispara no terceiro acerto. Recue antes.');
});

test('a champion in a line: two traits when both fit, else the first', () => {
  const brief = (...traits: string[]) => ({ key: 'brief.class.ASSASSIN', traits: traits.map((t) => `brief.trait.${t}`) });
  const words = (key: string) => ({
    'brief.class.ASSASSIN': 'Assassino — explode um alvo', 'brief.trait.cc': 'muito controle', 'brief.trait.mobile': 'muita mobilidade',
    'brief.trait.hard': 'exige muita mecânica e prática (difícil)',
  } as Record<string, string>)[key] ?? say(key);
  assert.strictEqual(shortBrief(brief('cc', 'mobile'), words), 'Assassino. Muito controle, muita mobilidade.');
  assert.strictEqual(shortBrief(brief('cc', 'hard'), words), 'Assassino. Muito controle.');
  assert.strictEqual(shortBrief(brief(), words), 'Assassino. Mata rápido um alvo frágil e sai.');
  assert.strictEqual(shortBrief(null, words), '');
});

test('a curated brief keeps its first clause', () => {
  assert.strictEqual(shortBrief({ key: 'brief.champ.X', traits: [] }, () => 'Faz isto — e depois aquilo'), 'Faz isto.');
});

test('every brief class has its short line in both languages', () => {
  const classes = Object.keys(pt).filter((k) => k.startsWith('brief.class.'));
  assert.ok(classes.length > 0);
  for (const key of classes) {
    const short = key.replace('brief.class.', 'loading.class.');
    assert.ok(short in pt, short);
    assert.ok(short in en, short);
  }
});

test('the tip to show first is the highest ranked rule among all allies', () => {
  const [top, next] = [ALLY_RULES[0][0], ALLY_RULES[1][0]];
  const ally = (...keys: string[]): AllyTip => ({ championId: 'X', role: null, tips: keys.map((key) => ({ key })) });
  assert.strictEqual(headlineTip([ally(next), ally(top)])?.key, top);
  assert.strictEqual(headlineTip([ally()]), null);
});

test('rank names', () => {
  assert.strictEqual(rankName(null, say), '');
  assert.strictEqual(rankName({ tier: null, division: null, wins: 0, losses: 0 }, say), say('rank.unranked'));
  assert.strictEqual(rankName({ tier: 'EMERALD', division: 'III', wins: 1, losses: 1 }, say), `${say('rank.EMERALD')} III`);
});

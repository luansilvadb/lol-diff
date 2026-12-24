// Temporary. The curated tables themselves, to check their transcription.
import { WEIGHTS } from '../../src/core/engine/builds/weights.ts';
import { ARCH_BEATS } from '../../src/core/engine/knowledge/archetypes.ts';
import { CHAMPIONS } from '../../src/core/engine/knowledge/champions.ts';
import { COUNTERS } from '../../src/core/engine/knowledge/counters.ts';
import { BRIEFS, KEYSTONE_TIPS } from '../../src/core/engine/knowledge/tips.ts';
import { ALLY_RULES } from '../../src/core/engine/team/allyTips.ts';
import type { Recorder } from './record.ts';

export function knowledgeCases(rec: Recorder) {
  const table = (name: string, value: unknown) => rec.add('knowledge', { table: name }, () => value);
  table('champions', CHAMPIONS);
  table('counters', Object.entries(COUNTERS));
  table('briefs', BRIEFS);
  table('tips', KEYSTONE_TIPS);
  table('beats', ARCH_BEATS);
  table('weights', WEIGHTS);
  table('allyRules', ALLY_RULES.map(([key]) => key));
}

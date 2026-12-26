// The items on screen while others are worked out: another question about the same champion in the
// same lane starts from what the champion usually buys, and showing that in between would change the
// build twice. The runes are worked out first, and are not waited for: a page chosen before for the
// same champion is where Rust starts from.
import type { Kit, Worked } from '../../core/recommendation/generatedTypes.ts';

export function steady<T extends { kit: Kit | null; items: Worked }>(next: T, last: Kit | null | undefined): T {
  const waiting = next.items.progress === 'quick' || next.items.progress === 'runes';
  if (!waiting || !next.kit || !last?.build.order.length) return next;
  const { championId, role, starters, boots, core, later, situational, full, order } = last.build;
  const { build } = next.kit;
  if (build.championId !== championId || build.role !== role) return next;
  return { ...next, kit: { ...next.kit, build: { ...build, starters, boots, core, later, situational, full, order } } };
}

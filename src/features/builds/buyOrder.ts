// The buy order as the champion page shows it: each item with why it is there.
import type { Build } from '../../core/recommendation/generatedTypes.ts';
import type { TextKey } from '../../core/shared/json.ts';

export interface BuyStep {
  id: number;
  reasons: TextKey[];
  // The stats that weighed most for the item (the engine's keys).
  stats: string[];
  // The finished boots this step grows into.
  upgrade: number | null;
}

export function buySteps(build: Build): BuyStep[] {
  const picked = new Map([...build.situational, ...build.later, ...build.core].map((item) => [item.id, item]));
  return build.order.map((id) => {
    if (build.boots && id === build.boots.id) return { id, reasons: build.boots.reasons, stats: [], upgrade: build.boots.upgrade };
    const item = picked.get(id);
    return { id, reasons: item?.reasons ?? [], stats: item?.stats ?? [], upgrade: null };
  });
}

// The keystone and rune trees of the strip; the whole block opens the details window.
import type { RecommendedRunes } from '../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { RuneIcon, useGameData } from '../../database/index.ts';

export function KitRunes({ runes, onDetails }: { runes: RecommendedRunes | null | undefined; onDetails: () => void }) {
  const t = useT();
  const data = useGameData();
  const keystone = runes?.selectedPerkIds[0];
  const trees = runes ? [data.rune(runes.primaryStyleId)?.name, data.rune(runes.subStyleId)?.name].filter(Boolean).join(', ') : '';
  return (
    <div className="draft-kit-runes">
      <RuneIcon id={keystone} size="lg" />
      <div>
        <strong>{data.rune(keystone)?.name ?? t('loadout.runes')}</strong>
        <span>{trees}</span>
        <button type="button" className="draft-details-open" onClick={onDetails}>{t('draft.details')}</button>
      </div>
    </div>
  );
}

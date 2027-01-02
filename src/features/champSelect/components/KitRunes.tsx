// The keystone and rune trees of the strip, or that there is no build; the whole block opens the
// details window.
import type { RecommendedRunes } from '../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { RuneIcon, useGameData } from '../../database/index.ts';

interface Props { runes: RecommendedRunes | null | undefined; failed: boolean; onDetails: () => void }

export function KitRunes({ runes, failed, onDetails }: Props) {
  const t = useT();
  const data = useGameData();
  const trees = runes ? [data.rune(runes.primaryStyleId)?.name, data.rune(runes.subStyleId)?.name].filter(Boolean).join(', ') : '';
  return (
    <div className="draft-kit-runes">
      {runes ? <RuneIcon id={runes.selectedPerkIds[0]} size="lg" /> : null}
      <div>
        <strong>{data.rune(runes?.selectedPerkIds[0])?.name ?? t('loadout.runes')}</strong>
        <span>{failed ? t('build.failed') : trees}</span>
        <button type="button" className="draft-details-open" onClick={onDetails}>{t('draft.details')}</button>
      </div>
    </div>
  );
}

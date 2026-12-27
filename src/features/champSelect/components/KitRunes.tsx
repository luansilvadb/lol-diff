// The keystone and rune trees of the strip, or how the search for them goes; the whole block opens
// the details window.
import type { RecommendedRunes } from '../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { Ghost, Tuning, type Found } from '../../builds/index.ts';
import { RuneIcon, useGameData } from '../../database/index.ts';

interface Props { runes: RecommendedRunes | null | undefined; found: Found; onDetails: () => void }

export function KitRunes({ runes, found, onDetails }: Props) {
  const t = useT();
  const data = useGameData();
  const trees = runes ? [data.rune(runes.primaryStyleId)?.name, data.rune(runes.subStyleId)?.name].filter(Boolean).join(', ') : '';
  const keystone = runes ? <RuneIcon id={runes.selectedPerkIds[0]} size="lg" /> : <Ghost shape="rune-icon lg" />;
  return (
    <div className="draft-kit-runes">
      {found.failed ? null : keystone}
      <div>
        <strong>{data.rune(runes?.selectedPerkIds[0])?.name ?? t('loadout.runes')}</strong>
        {found.again || !runes ? <Tuning found={found} /> : <span>{trees}</span>}
        <button type="button" className="draft-details-open" onClick={onDetails}>{t('draft.details')}</button>
      </div>
    </div>
  );
}

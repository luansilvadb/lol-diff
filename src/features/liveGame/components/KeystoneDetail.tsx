// The lane opponent's keystone: what to watch out for and what the rune does.
import type { EnemyKeystone } from '../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { useGameData } from '../../database/index.ts';
import { WatchLine } from '../../builds/index.ts';

export function KeystoneDetail({ entry }: { entry: EnemyKeystone }) {
  const t = useT();
  const description = useGameData().rune(entry.keystone)?.description;
  return (
    <div className="ld-detail">
      <WatchLine entry={entry} withChampion />
      {entry.predicted ? <p className="muted small">{t('rune.typicalHint')}</p> : null}
      {/* Sanitized Data Dragon markup, as in the rune tooltip. */}
      {description ? <div className="item-desc" dangerouslySetInnerHTML={{ __html: description }} /> : null}
    </div>
  );
}

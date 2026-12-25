// The player's own rune page compared with the recommended one.
import type { Build } from '../../../core/recommendation/generatedTypes.ts';
import type { ClientRunePage } from '../../../core/lcu/types.ts';
import type { LiveRunePage } from '../../../core/live/types.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { RuneIcon, useGameData } from '../../database/index.ts';
import { runeVerdict } from '../verdicts.ts';

export function CurrentPage({ build, current }: { build: Build; current: ClientRunePage | LiveRunePage | null | undefined }) {
  const t = useT();
  const data = useGameData();
  const v = build.runes ? runeVerdict(build.runes, current) : null;
  if (!v || !current) return null;
  const sub = data.rune(current.subStyleId);
  return (
    <div className={`loadout-current ${v}`}>
      <span className="muted">{t('loadout.yourPage')}</span>
      {current.selectedPerkIds.slice(0, 6).map((id) => <RuneIcon key={id} id={id} size="sm" />)}
      <strong>{data.rune(current.selectedPerkIds[0])?.name || ''}</strong>
      {sub ? <span className="muted">{`+ ${sub.name}`}</span> : null}
      <span className="loadout-verdict">{t(`loadout.${v}`)}</span>
    </div>
  );
}

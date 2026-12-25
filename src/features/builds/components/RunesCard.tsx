// The recommended runes at a glance: the keystone with both trees, then the other five.
import type { Build } from '../../../core/recommendation/generatedTypes.ts';
import type { ClientRunePage } from '../../../core/lcu/types.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { RuneIcon, useGameData } from '../../database/index.ts';
import { runeVerdict } from '../verdicts.ts';

export function RunesCard({ build, current }: { build: Build; current: ClientRunePage | null | undefined }) {
  const t = useT();
  const data = useGameData();
  if (!build.runes) return null;
  const { primaryStyleId, subStyleId, selectedPerkIds: ids } = build.runes;
  const name = (id: number) => data.rune(id)?.name || '';
  const verdict = runeVerdict(build.runes, current);
  return (
    <section className="sup cp-card cp-runes">
      <h2 className="cap">{t('loadout.runes')}</h2>
      <div className="cp-keystone">
        <RuneIcon id={ids[0]} />
        <div>
          <strong>{name(ids[0])}</strong>
          <span>{t('build.trees', { primary: name(primaryStyleId), secondary: name(subStyleId) })}</span>
        </div>
      </div>
      <ul>{ids.slice(1, 6).map((id) => <li key={id}><RuneIcon id={id} />{name(id)}</li>)}</ul>
      {verdict ? <p className={`cp-verdict ${verdict}`}>{`${t('loadout.yourPage')} ${t(`loadout.${verdict}`)}`}</p> : null}
    </section>
  );
}

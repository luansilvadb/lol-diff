// The recommended runes at a glance: the keystone with both trees, then the other five.
import type { Build } from '../../../core/recommendation/generatedTypes.ts';
import type { ClientRunePage } from '../../../core/lcu/types.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { RuneIcon, useGameData } from '../../database/index.ts';
import { runeVerdict } from '../verdicts.ts';

interface Props { build: Build; current: ClientRunePage | null | undefined }

export function RunesCard({ build, current }: Props) {
  const t = useT();
  const data = useGameData();
  const { runes } = build;
  if (!runes) return null;
  const ids = runes.selectedPerkIds;
  const name = (id: number) => data.rune(id)?.name || '';
  const verdict = runeVerdict(runes, current);
  return (
    <section className="sup cp-card cp-runes">
      <h2 className="cap">{t('loadout.runes')}</h2>
      <div className="cp-keystone">
        <RuneIcon id={ids[0]} />
        <div>
          <strong>{name(ids[0])}</strong>
          <span>{t('build.trees', { primary: name(runes.primaryStyleId), secondary: name(runes.subStyleId) })}</span>
        </div>
      </div>
      <ul>{ids.slice(1, 6).map((id) => <li key={id}><RuneIcon id={id} />{name(id)}</li>)}</ul>
      {verdict ? <p className={`cp-verdict ${verdict}`}>{`${t('loadout.yourPage')} ${t(`loadout.${verdict}`)}`}</p> : null}
    </section>
  );
}

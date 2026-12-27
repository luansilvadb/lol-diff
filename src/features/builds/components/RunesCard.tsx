// The recommended runes at a glance: the keystone with both trees, then the other five.
import type { Build } from '../../../core/recommendation/generatedTypes.ts';
import type { ClientRunePage } from '../../../core/lcu/types.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { RuneIcon, useGameData } from '../../database/index.ts';
import type { Found } from '../tuning.ts';
import { runeVerdict } from '../verdicts.ts';
import { Ghost } from './Ghost.tsx';

interface Props { build: Build | null; found: Found; current: ClientRunePage | null | undefined }

export function RunesCard({ build, found, current }: Props) {
  const t = useT();
  const data = useGameData();
  const runes = found.runes ? build?.runes : null;
  if (found.runes && !runes) return null;
  const ids = runes?.selectedPerkIds ?? [];
  const name = (id: number) => data.rune(id)?.name || '';
  const verdict = runes ? runeVerdict(runes, current) : null;
  return (
    <section className="sup cp-card cp-runes" aria-busy={!runes}>
      <h2 className="cap">{t('loadout.runes')}</h2>
      <div className="cp-keystone">
        {runes ? <RuneIcon id={ids[0]} /> : <Ghost shape="rune-icon" />}
        <div>
          <strong>{runes ? name(ids[0]) : <Ghost shape="line" />}</strong>
          <span>{runes ? t('build.trees', { primary: name(runes.primaryStyleId), secondary: name(runes.subStyleId) }) : <Ghost shape="line" />}</span>
        </div>
      </div>
      <ul>
        {runes ? ids.slice(1, 6).map((id) => <li key={id}><RuneIcon id={id} />{name(id)}</li>)
          : Array.from({ length: 5 }, (_, i) => <li key={i}><Ghost shape="rune-icon" /><Ghost shape="line" /></li>)}
      </ul>
      {verdict ? <p className={`cp-verdict ${verdict}`}>{`${t('loadout.yourPage')} ${t(`loadout.${verdict}`)}`}</p> : null}
    </section>
  );
}

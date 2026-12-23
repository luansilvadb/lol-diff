// The lane opponent the build is for: the enemies of the match first, then every other champion.
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { useGameData } from '../../database/index.ts';
import type { BuildTarget } from '../BuildService.ts';

interface Props {
  choice: BuildTarget;
  choose: (patch: Partial<BuildTarget>) => void;
}

export function OpponentSelect({ choice, choose }: Props) {
  const { t, locale } = useTranslator();
  const data = useGameData();
  const all = [...data.champions].sort((a, b) => a.name.localeCompare(b.name, locale));
  const enemies = (choice.enemyIds || []).filter((id) => data.champ(id));
  const option = (id: string) => <option key={id} value={id}>{data.champName(id)}</option>;
  return (
    <label className="cp-field">
      {t('build.against')}
      <select value={choice.enemyId ?? ''} onChange={(e) => choose({ enemyId: e.target.value || null })}>
        <option value="">{t('build.anyEnemy')}</option>
        {enemies.length ? <optgroup label={t('build.inMatch')}>{enemies.map(option)}</optgroup> : null}
        <optgroup label={t('build.allChampions')}>{all.filter((c) => !enemies.includes(c.id)).map((c) => option(c.id))}</optgroup>
      </select>
    </label>
  );
}

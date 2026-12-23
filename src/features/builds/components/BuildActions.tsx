// What the build is for (opponent and role) and what can be sent to the client, with why not
// when it cannot.
import { ROLES, type Role } from '../../../core/data/types.ts';
import type { Build } from '../../../core/engine/types.ts';
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { useGameData } from '../../database/index.ts';
import type { BuildTarget } from '../BuildService.ts';
import { useExports } from '../hooks/useExports.ts';

interface Props {
  choice: BuildTarget;
  choose: (patch: Partial<BuildTarget>) => void;
  build: Build | null;
  connected: boolean;
  inChampSelect: boolean;
}

export function BuildActions({ choice, choose, build, connected, inChampSelect }: Props) {
  const { t, locale } = useTranslator();
  const data = useGameData();
  const exports = useExports();
  const all = [...data.champions].sort((a, b) => a.name.localeCompare(b.name, locale));
  const enemies = (choice.enemyIds || []).filter((id) => data.champ(id));
  const why = !connected ? t('build.needClient') : inChampSelect ? null : t('loadout.needChampSelect');
  const option = (id: string) => <option key={id} value={id}>{data.champName(id)}</option>;
  return (
    <div className="cp-actions">
      <label className="cp-field">
        {t('build.against')}
        <select value={choice.enemyId ?? ''} onChange={(e) => choose({ enemyId: e.target.value || null })}>
          <option value="">{t('build.anyEnemy')}</option>
          {enemies.length ? <optgroup label={t('build.inMatch')}>{enemies.map(option)}</optgroup> : null}
          <optgroup label={t('build.allChampions')}>{all.filter((c) => !enemies.includes(c.id)).map((c) => option(c.id))}</optgroup>
        </select>
      </label>
      <label className="cp-field">
        {t('champions.role')}
        <select value={choice.role ?? ''} onChange={(e) => choose({ role: e.target.value as Role })}>
          {ROLES.map((r) => <option key={r} value={r}>{t(`role.${r}`)}</option>)}
        </select>
      </label>
      <button type="button" className="cp-btn primary" disabled={!connected || !build} onClick={() => { if (build) void exports.itemSet(build); }}>
        {t('build.export')}
      </button>
      <button type="button" className="cp-btn" disabled={!connected || !build?.runes} onClick={() => { if (build) void exports.runes(build); }}>
        {t('build.applyRunes')}
      </button>
      <button type="button" className="cp-btn" disabled={!inChampSelect || !build} onClick={() => { if (build) void exports.spells(build); }}>
        {t('loadout.exportSpells')}
      </button>
      {why ? <p className="cp-why">{why}</p> : null}
    </div>
  );
}

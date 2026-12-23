// The build route: the champion page of the target, opened at its build; without a champion,
// the choice of one.
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { ChampionView, useChampionPicker, useGameData } from '../../database/index.ts';
import { BuildService } from '../BuildService.ts';

export function BuildView() {
  const t = useT();
  const data = useGameData();
  const service = useService(BuildService);
  const { championId } = useStore(service.store).target;
  const pick = useChampionPicker();
  if (data.champ(championId)) return <ChampionView id={championId!} atBuild />;
  const choose = async () => {
    const id = await pick({});
    if (id) service.setTarget({ championId: id, enemyId: null, role: data.champ(id)?.positions[0] ?? null });
  };
  return (
    <div className="cp">
      <h1 className="cap">{t('build.title')}</h1>
      <p>{t('build.pickChampion')}</p>
      <button type="button" className="cp-btn primary cp-pick" onClick={() => { void choose(); }}>{t('build.choose')}</button>
    </div>
  );
}

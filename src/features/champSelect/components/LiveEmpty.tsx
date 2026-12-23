// The live view while there is no champion select.
import { useService } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { StageEmpty } from '../../../shared/ui/StageEmpty.tsx';
import { ChampSelectService } from '../ChampSelectService.ts';

export function LiveEmpty() {
  const t = useT();
  const service = useService(ChampSelectService);
  return (
    <div className="draft-empty">
      <StageEmpty title={t('draft.liveEmpty')} hint={t('draft.liveEmptyHint')}>
        <button type="button" className="btn primary" onClick={() => service.setSource('manual')}>{t('draft.useManual')}</button>
      </StageEmpty>
    </div>
  );
}

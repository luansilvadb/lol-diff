// The live view while there is no champion select, with what is missing: the client or the select.
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { StageEmpty } from '../../../shared/ui/StageEmpty.tsx';
import { ClientService } from '../../client/index.ts';
import { ChampSelectService } from '../ChampSelectService.ts';

export function LiveEmpty() {
  const t = useT();
  const service = useService(ChampSelectService);
  const { lcu } = useStore(useService(ClientService).store);
  return (
    <div className="draft-empty">
      <StageEmpty title={t(lcu.connected ? 'draft.liveEmpty' : 'draft.liveClosed')} hint={t(lcu.connected ? 'draft.liveEmptyHint' : 'draft.liveClosedHint')}>
        <button type="button" className="btn primary" onClick={() => service.setSource('manual')}>{t('draft.useManual')}</button>
      </StageEmpty>
    </div>
  );
}

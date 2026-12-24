// Shown instead of the screens that need the database while there is none. It asks for nothing:
// the app gets the data by itself and this screen goes.
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { EmptyScreen } from '../../../shared/ui/EmptyScreen.tsx';
import { StageEmpty } from '../../../shared/ui/StageEmpty.tsx';
import { DatabaseService } from '../DatabaseService.ts';
import { preparationHint } from '../preparation.ts';

export function PreparationView() {
  const t = useT();
  const { situation } = useStore(useService(DatabaseService).store);
  return (
    <EmptyScreen>
      <StageEmpty title={t('preparation.title')} hint={preparationHint(situation?.problem ?? null, t)} />
    </EmptyScreen>
  );
}

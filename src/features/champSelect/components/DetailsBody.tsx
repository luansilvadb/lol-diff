// Everything about a champion in this draft that does not fit the screen: all the reasons, the
// setup compared with the client's and more counters.
import { useT } from '../../../shared/i18n/useT.ts';
import { foundOf } from '../../builds/index.ts';
import { useDraft } from '../hooks/useDraft.ts';
import type { DraftModel, Source } from '../types.ts';
import { DetailsSections } from './DetailsSections.tsx';

interface Props { source: Source; model: DraftModel; championId: string; onOpen: (championId: string) => void }

export function DetailsBody({ source, model, championId, onOpen }: Props) {
  const t = useT();
  const { value: screen, error, old } = useDraft(source, model, championId);
  if (error && !screen) throw error;
  // The answer on screen may still be the one of the champion before.
  if (screen?.focus !== championId) return <p className="muted">{t('common.loading')}</p>;
  return <DetailsSections screen={screen} found={foundOf(screen, error, old)} model={model} championId={championId} onOpen={onOpen} />;
}

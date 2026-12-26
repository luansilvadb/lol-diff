// The "?" of a recommended item, or of the whole build: it opens what weighed in the choice.
import type { ItemQuestion } from '../../../../core/recommendation/generatedTypes.ts';
import { useService } from '../../../../shared/hooks/services.tsx';
import { useT } from '../../../../shared/i18n/useT.ts';
import { ModalController } from '../../../../shared/ui/overlays/ModalController.tsx';
import { useGameData } from '../../../database/index.ts';
import { WhyCard } from './WhyCard.tsx';

interface Props {
  // What the recommendation answered; without it there is nothing to ask again.
  question: ItemQuestion | null | undefined;
  order: number[];
  // Null for the build.
  item?: number | null;
}

export function WhyButton({ question, order, item = null }: Props) {
  const t = useT();
  const data = useGameData();
  const modal = useService(ModalController);
  if (!question || !order.length || (item !== null && !order.includes(item))) return null;
  const name = data.item(item)?.name;
  const title = name ? t('why.title', { item: name }) : t('why.openBuild');
  const open = () => modal.open({ title, small: true, body: <WhyCard request={{ question, order, item }} /> });
  return <button type="button" className="why-open" aria-haspopup="dialog" aria-label={title} title={t(name ? 'why.open' : 'why.openBuild')} onClick={open}>?</button>;
}

// Why an item or a build, at a glance: one sentence, the drawing of what weighed and the item that
// came second. Until it is worked out the drawing is there, unlit.
import type { WhyRequest } from '../../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../../shared/i18n/useT.ts';
import { ItemIcon, useGameData } from '../../../database/index.ts';
import { useWhyCard } from '../../hooks/useWhyCard.ts';
import { BadAdvice } from './BadAdvice.tsx';
import { WhyDrawing } from './WhyDrawing.tsx';

export function WhyCard({ request }: { request: WhyRequest }) {
  const t = useT();
  const data = useGameData();
  const { card, stage } = useWhyCard(request);
  const sentence = () => {
    if (stage === 'working') return t('why.waiting');
    if (stage === 'failed' || !card) return t('why.failed');
    const [one, two] = card.because.map((reason) => t(reason.key, reason.params));
    if (!one) return t('why.nothing');
    const key = request.item === null ? 'why.chosenBuild' : 'why.chosen';
    return two ? t(key, { one, two }) : t(`${key}One`, { one });
  };
  const second = stage === 'done' ? data.item(card?.second?.id) : null;
  return (
    <div className="why" aria-busy={stage === 'working'}>
      <p className="why-sentence" role="status">{sentence()}</p>
      {card ? <WhyDrawing card={card} item={request.item} /> : <div className="why-blank" />}
      <div className="why-foot">
        {second && card?.second ? (
          <p className="why-second"><ItemIcon id={second.id} size="sm" /><span>{t(card.second.key, { item: second.name })}</span></p>
        ) : null}
        <BadAdvice request={request} card={card} />
      </div>
    </div>
  );
}

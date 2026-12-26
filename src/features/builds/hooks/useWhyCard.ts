// What a "?" card shows: at once what is known of it, and then all of it.
import { useEffect, useState } from 'react';
import type { WhyCard, WhyRequest } from '../../../core/recommendation/generatedTypes.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { EngineService } from '../EngineService.ts';

export type WhyStage = 'working' | 'done' | 'failed';

export function useWhyCard(request: WhyRequest): { card: WhyCard | null; stage: WhyStage } {
  const engine = useService(EngineService);
  const [state, setState] = useState<{ card: WhyCard | null; stage: WhyStage }>({ card: null, stage: 'working' });
  useEffect(() => {
    let open = true;
    const show = (stage: WhyStage) => (card: WhyCard) => { if (open) setState({ card, stage }); };
    engine.why(request, show('working')).then(show('done'), (error) => {
      console.error('[engine]', error);
      // What was known already stays.
      if (open) setState(({ card }) => ({ card, stage: card?.known ? 'done' : 'failed' }));
    });
    return () => { open = false; };
  }, [engine, request]);
  return state;
}

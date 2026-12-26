// "I disagree": keeps on this computer all it takes to look into a recommendation, with a sentence
// of the player's if they care to write one.
import { useId, useState, type FormEvent } from 'react';
import type { WhyCard, WhyRequest } from '../../../../core/recommendation/generatedTypes.ts';
import { errorKey } from '../../../../core/shared/errorKey.ts';
import { errorMessage } from '../../../../platform/index.ts';
import { useService } from '../../../../shared/hooks/services.tsx';
import { useT } from '../../../../shared/i18n/useT.ts';
import { ReportService } from '../../ReportService.ts';

type Stage = 'closed' | 'writing' | 'saving' | 'saved';

export function BadAdvice({ request, card }: { request: WhyRequest; card: WhyCard | null }) {
  const t = useT();
  const id = useId();
  const reports = useService(ReportService);
  const [stage, setStage] = useState<Stage>('closed');
  const [note, setNote] = useState('');
  const [error, setError] = useState<string | null>(null);
  const save = async (e: FormEvent) => {
    e.preventDefault();
    setStage('saving');
    setError(null);
    try {
      await reports.save(request, card, note);
      setStage('saved');
    } catch (err) {
      console.error('[report]', err);
      setError(t('why.badFailed', { error: t(errorKey(errorMessage(err))) }));
      setStage('writing');
    }
  };
  if (stage === 'saved') return <p className="why-saved" role="status">{t('why.badSaved')}</p>;
  if (stage === 'closed') return <button type="button" className="btn small ghost why-bad" onClick={() => setStage('writing')}>{t('why.bad')}</button>;
  return (
    <form className="why-form" onSubmit={(e) => { void save(e); }}>
      <label htmlFor={id}>{t('why.badNote')}</label>
      <input id={id} className="input" autoFocus maxLength={300} value={note} onChange={(e) => setNote(e.target.value)} />
      <button type="submit" className="btn small primary" disabled={stage === 'saving'}>{t('why.badSave')}</button>
      {error ? <p role="alert">{error}</p> : null}
    </form>
  );
}

// The game data in use: what it holds, looking for a newer patch and downloading it.
import { errorKey } from '../../../core/shared/errorKey.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { VersionCard } from '../../appUpdate/index.ts';
import { DatabaseService } from '../../database/index.ts';
import { databaseCard, type CardAction } from '../databaseCard.ts';
import { useDatabaseJob } from '../hooks/useDatabaseJob.ts';

export function DatabaseCard() {
  const { t, lang, locale } = useTranslator();
  const { data, progress } = useStore(useService(DatabaseService).store);
  const job = useDatabaseJob();
  const { status } = useStore(job.store);
  const card = databaseCard({ meta: data?.meta ?? null, job: status, progress, date: (iso) => new Date(iso).toLocaleDateString(locale) });
  const run = (action: CardAction) => { void (action.kind === 'check' ? job.check() : job.download(lang)); };
  const detail = card.error ? String(card.status.params?.error ?? '') : undefined;
  const params = detail === undefined ? card.status.params : { error: t(errorKey(detail)) };
  return (
    <VersionCard title={t(card.title.key, card.title.params)} status={t(card.status.key, params)} error={card.error} detail={detail} pct={card.pct}>
      {card.actions.map((a) => (
        <button key={a.key} type="button" className={`btn ${a.primary ? 'primary' : ''}`} disabled={a.disabled} onClick={() => run(a)}>{t(a.key)}</button>
      ))}
    </VersionCard>
  );
}

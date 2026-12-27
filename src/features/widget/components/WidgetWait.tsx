// The place of the next item and of the buy order while the first build of the match is being worked
// out, or the line that says it could not be.
import { useT } from '../../../shared/i18n/useT.ts';
import { Ghost, Tuning, type Found } from '../../builds/index.ts';

export function WidgetWait({ found }: { found: Found }) {
  const t = useT();
  const waiting = !found.failed;
  return (
    <>
      <div className="w-next">
        <div className="w-next-top">
          {waiting ? <div className="w-art"><Ghost shape="item-icon" /></div> : null}
          <div className="w-title"><span>{t('live.suggestion')}</span><Tuning found={found} /></div>
        </div>
        {waiting ? <><div className="w-progress" aria-hidden="true" /><Ghost shape="line wide" /></> : null}
      </div>
      {waiting ? (
        <>
          <div className="w-strip"><Ghost shape="item-icon" count={6} /></div>
          <div className="w-row"><Ghost shape="w-spell" /><div className="w-row-text"><Ghost shape="line" /></div></div>
        </>
      ) : null}
    </>
  );
}

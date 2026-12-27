// The place of the suggestion while the first one of the match is being worked out, or the line
// that says it could not be.
import { useT } from '../../../../shared/i18n/useT.ts';
import { Ghost, Tuning, type Found } from '../../../builds/index.ts';

export function SuggestionWait({ found }: { found: Found }) {
  const t = useT();
  return (
    <section className="sup lv-card lv-pick" aria-label={t('live.pickLabel')} aria-busy={!found.failed}>
      <div className="lv-pick-top">
        <div className="lv-pick-head">
          {found.failed ? null : <Ghost shape="item-icon" />}
          <div className="lv-pick-name"><div className="lv-kicker">{t('live.suggestion')}</div><Tuning found={found} /></div>
        </div>
        {found.failed ? null : <div aria-hidden="true"><div className="lv-progress" /><div className="lv-gold-of"><Ghost shape="line" /></div></div>}
      </div>
      {found.failed ? null : (
        <>
          <div className="lv-why"><div><Ghost shape="line wide" count={2} /></div></div>
          <div className="lv-others">
            <h3>{t('live.otherOptions')}</h3>
            <div>
              {[0, 1].map((i) => (
                <div key={i} className="lv-option" aria-hidden="true"><Ghost shape="item-icon" /><span className="lv-option-text"><Ghost shape="line" count={2} /></span></div>
              ))}
            </div>
          </div>
        </>
      )}
    </section>
  );
}

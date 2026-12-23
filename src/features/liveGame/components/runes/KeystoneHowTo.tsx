// How to play the keystone. When the suggestion is another one, the two texts are one switch
// apart: stacked, they push the button that applies the suggestion out of the window.
import { useRef, useState } from 'react';
import { useEntrance } from '../../../../shared/hooks/useEntrance.ts';
import { useT } from '../../../../shared/i18n/useT.ts';
import { sentences } from '../../loadingText.ts';

interface Props {
  // The "how to use" key of the keystone being played, when it has one.
  use: string | null;
  suggested: { name: string; use: string } | null;
}

export function KeystoneHowTo({ use, suggested }: Props) {
  const t = useT();
  const [picked, setPicked] = useState(false);
  const other = suggested && (picked || !use) ? suggested : null;
  const shown = other?.use ?? use;
  const text = useRef<HTMLDivElement>(null);
  useEntrance(text, shown, { first: false, items: ':scope > p', from: 'translateX(-12px)' });
  if (!shown) return null;
  const otherLabel = suggested ? t('live.howToSuggested', { name: suggested.name }) : '';
  return (
    <div ref={text} className={`lv-howto ${other ? 'suggested' : ''}`}>
      {use && suggested ? (
        <div className="lv-howto-pick" role="group" aria-label={t('live.howTo')}>
          <button type="button" aria-pressed={!other} onClick={() => setPicked(false)}>{t('live.howTo')}</button>
          <button type="button" aria-pressed={!!other} onClick={() => setPicked(true)}>{otherLabel}</button>
        </div>
      ) : <h4>{other ? otherLabel : t('live.howTo')}</h4>}
      <p>{sentences(t(shown))}</p>
    </div>
  );
}

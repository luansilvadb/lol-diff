// When the numbers of the tab were measured, for the header of the screen.
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { useMaybeGameData } from '../../database/index.ts';
import { stampText } from '../text.ts';

export function ProgressStamp() {
  const text = useTranslator();
  const latest = useMaybeGameData()?.progress.at(-1);
  return latest ? <span className="pr-stamp">{stampText(latest, text)}</span> : null;
}

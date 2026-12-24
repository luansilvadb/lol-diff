// What the screen shown while there is no data says about the wait.
import type { DatabaseProblem } from '../../core/data/types.ts';
import { errorKey } from '../../core/shared/errorKey.ts';
import type { Translator } from '../../shared/i18n/Translator.ts';

export function preparationHint(problem: DatabaseProblem | null, t: Translator['t']): string {
  if (!problem) return t('preparation.working');
  // Only a problem of this PC has something the player can do about it beyond the connection.
  if (problem.cause === 'local') return t('preparation.local', { advice: t(errorKey(problem.detail)) });
  return t(`preparation.${problem.cause}`);
}

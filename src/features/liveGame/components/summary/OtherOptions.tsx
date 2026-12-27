// The options beside the suggestion. Each takes its place when picked, but before the first purchase
// and with nothing left to buy they are only there to be known.
import type { Advice } from '../../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../../shared/i18n/useT.ts';
import { OptionItem } from './OptionItem.tsx';

interface Props { options: Advice['others']; state: Advice['state']; starting: boolean; explained: boolean; onPick: (id: number) => void }

export function OtherOptions({ options, state, starting, explained, onPick }: Props) {
  const t = useT();
  if (!options.length) return null;
  return (
    <div className="lv-others">
      <h3>{t(starting ? 'live.later' : state === 'done' ? 'build.situational' : 'live.otherOptions')}</h3>
      <div>{options.map((o) => <OptionItem key={o.id} option={o} explained={explained} onPick={state === 'item' ? () => onPick(o.id) : undefined} />)}</div>
    </div>
  );
}

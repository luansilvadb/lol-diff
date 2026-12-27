// The place of one item of the buy order that is still being worked out.
import { cx } from '../../../shared/lib/format.ts';
import { Ghost } from './Ghost.tsx';

export function GhostStep({ first }: { first: boolean }) {
  return (
    <li className={cx('cp-step', first && 'cp-start')} aria-hidden="true">
      <span className="cp-step-icon"><Ghost shape="item-icon" /></span>
      <Ghost shape="line" />
      <span className="cp-step-parts"><Ghost shape="line" /></span>
      <span className="cp-step-why"><Ghost shape="line" count={2} /></span>
    </li>
  );
}

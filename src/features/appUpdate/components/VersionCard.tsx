// A version and what is known about it, its buttons and, while it downloads, the progress.
import type { ReactNode } from 'react';

interface Props {
  title: string;
  status: string;
  error: boolean;
  // The technical message behind an error, on hover.
  detail?: string;
  pct: number | null;
  children: ReactNode;
}

export function VersionCard({ title, status, error, detail, pct, children }: Props) {
  return (
    <div className="sup set-version">
      <div className="set-version-row">
        <div className="set-version-text">
          <strong className="cap num">{title}</strong>
          <span role="status" className={error ? 'set-failed' : ''} title={detail}>{status}</span>
        </div>
        {children}
      </div>
      {pct === null ? null : (
        <div className="set-version-bar" role="progressbar" aria-label={status} aria-valuemin={0} aria-valuemax={100} aria-valuenow={pct}>
          <div style={{ width: `${pct}%` }} />
        </div>
      )}
    </div>
  );
}

// The search of a list: a magnifier and the text on a line that lights up while typing. The
// label is also the placeholder.
import type { KeyboardEvent, Ref } from 'react';
import { SearchIcon } from './icons.tsx';

interface Props {
  label: string;
  value: string;
  onChange: (value: string) => void;
  autoFocus?: boolean;
  onKeyDown?: (e: KeyboardEvent<HTMLInputElement>) => void;
  ref?: Ref<HTMLInputElement>;
}

export function SearchField({ label, value, onChange, autoFocus = false, onKeyDown, ref }: Props) {
  return (
    <label className="search-field">
      <SearchIcon />
      <input ref={ref} type="search" aria-label={label} placeholder={label} value={value} autoFocus={autoFocus}
        onChange={(e) => onChange(e.target.value)} onKeyDown={onKeyDown} />
      <span className="hz" aria-hidden="true" />
    </label>
  );
}

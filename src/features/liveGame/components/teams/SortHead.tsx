// A column header that orders the table by its column.
import type { TeamSort } from '../../types.ts';

interface Props { column: TeamSort; label: string; sort: TeamSort; onSort: (column: TeamSort) => void }

export function SortHead({ column, label, sort, onSort }: Props) {
  const active = sort === column;
  // Lanes go top to support; the figures from the largest down.
  const direction = column === 'role' ? 'ascending' : 'descending';
  return (
    <th scope="col" aria-sort={active ? direction : undefined}>
      <button type="button" className="lv-sort" onClick={() => onSort(column)}>
        {label}{active ? <span aria-hidden="true">{direction === 'ascending' ? '▲' : '▼'}</span> : null}
      </button>
    </th>
  );
}

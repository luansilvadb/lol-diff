// The arrow beside the title of the column a table is sorted by. Its direction is in the aria-sort
// of the heading.
export function SortMark({ descending }: { descending: boolean }) {
  return <span className="sort-mark" aria-hidden="true">{descending ? '▼' : '▲'}</span>;
}

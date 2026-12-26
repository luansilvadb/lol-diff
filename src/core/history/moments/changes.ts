// What changed from one plain value to the next, and the next one back from that. Two questions of
// the same match differ in a few numbers out of hundreds.
import type { RawJson } from '../../shared/json.ts';

const isObject = (value: RawJson) => typeof value === 'object' && value !== null;
const isList = Array.isArray;

// Undefined when nothing did. A key no longer there is null: a question has no other null. Of a
// list with as many entries as before, the entries that changed, by their place.
export function changes(before: RawJson, after: RawJson): RawJson {
  if (JSON.stringify(before) === JSON.stringify(after)) return undefined;
  const alike = isObject(before) && isObject(after) && isList(before) === isList(after);
  if (!alike || (isList(after) && (after.length !== before.length || !after.some(isObject)))) return after;
  const changed: Record<string, RawJson> = {};
  for (const key of new Set([...Object.keys(before), ...Object.keys(after)])) {
    const now = after[key] === undefined ? null : changes(before[key], after[key]);
    if (now !== undefined && !(now === null && before[key] === undefined)) changed[key] = now;
  }
  return changed;
}

export function changedBack(before: RawJson, changed: RawJson): RawJson {
  if (changed === undefined) return before;
  if (!isObject(changed) || isList(changed) || !isObject(before)) return changed;
  const after = isList(before) ? [...before] : { ...before };
  for (const [key, value] of Object.entries(changed)) {
    if (value === null) delete after[key];
    else after[key] = changedBack(before[key], value);
  }
  return after;
}

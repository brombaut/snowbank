import type { Category } from './api';

/** Categories by group, in the API's order (group, then name). */
export function byGroup(categories: Category[]): [string, Category[]][] {
  const groups = new Map<string, Category[]>();
  for (const c of categories) groups.set(c.group, [...(groups.get(c.group) ?? []), c]);
  return [...groups];
}

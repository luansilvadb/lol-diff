// A role's icon and name; nothing when the role is unknown.
import { useT } from '../i18n/useT.ts';
import { RoleIcon } from './icons.tsx';

export function RoleBadge({ role }: { role: string | null | undefined }) {
  const t = useT();
  if (!role) return null;
  return <span className="role-badge"><RoleIcon role={role} />{t(`role.${role}`)}</span>;
}

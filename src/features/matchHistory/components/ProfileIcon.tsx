// An account's profile icon (the icons are not in the local database); without it (offline, an
// icon newer than the files) the circle stays plain.
import { profileIconUrls } from '../../../shared/lib/communityDragon.ts';

export function ProfileIcon({ id, size = '' }: { id: number | null | undefined; size?: '' | 'sm' | 'lg' }) {
  const urls = id ? profileIconUrls(id) : null;
  return (
    <div className={`profile-icon ${size}`}>
      {urls ? <img src={urls[0]} alt="" onError={(e) => { if (e.currentTarget.src !== urls[1]) e.currentTarget.src = urls[1]; }} /> : null}
    </div>
  );
}

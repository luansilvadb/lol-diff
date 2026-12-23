// What the enemy team hits with and what else it brings, in two lines.
import type { TextKey } from '../../../../core/shared/json.ts';
import { useT } from '../../../../shared/i18n/useT.ts';
import { damageProfile } from '../../headline.ts';

export function ThreatNote({ threats }: { threats: TextKey[] }) {
  const t = useT();
  const profile = damageProfile(threats);
  if (!profile) return <div />;
  const words = profile.also.slice(0, 2).map((w) => t(`live.threatWord.${w}`));
  const also = words.length > 1 ? t('live.and', { a: words[0], b: words[1] }) : words[0];
  return (
    <div className="lv-threat" title={threats.map((x) => t(x.key, x.params)).join('\n')}>
      <strong>{t(`live.damage.${profile.kind}`, { ad: profile.ad, ap: profile.ap })}</strong>
      <span>{also ? t('live.alsoEnemy', { what: also.charAt(0).toLocaleUpperCase() + also.slice(1) }) : t('live.noOtherThreat')}</span>
    </div>
  );
}

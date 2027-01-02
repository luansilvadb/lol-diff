// Line icons of the sidebar, the search, the download and the ends of a row, and the position glyphs (lane
// highlighted on a 3-lane map square).
// The paths are constants of this file, never user data.
// The sidebar's sections (SectionName).
const stroke = 'fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"';
const NAV: Record<string, string> = {
  now: `<path ${stroke} d="M3 16h18M6 16a6 6 0 0 1 12 0M12 4v2.5M4.8 8.2l1.7 1.6M19.2 8.2l-1.7 1.6M8 20h8"/>`,
  history: `<path ${stroke} d="M4 12a8 8 0 1 0 2.6-5.9M4 4.5V8h3.5M12 8v4.4l3 1.8"/>`,
  library: `<path ${stroke} d="M5 4h4v16H5zM11 4h3v16h-3zM16.5 5.2l3-.8 3 14.6-3 .8z"/>`,
  settings: `<path ${stroke} d="M4 7h9M17 7h3M4 17h3M11 17h9"/><circle ${stroke} cx="15" cy="7" r="2"/><circle ${stroke} cx="9" cy="17" r="2"/>`,
};
const SEARCH = `<circle ${stroke} cx="10.5" cy="10.5" r="6"/><path ${stroke} d="M15 15l5 5"/>`;
const SIDES = { back: `<path ${stroke} d="M14.5 6l-6 6 6 6"/>`, next: `<path ${stroke} d="M9.5 6l6 6-6 6"/>` };
const DOWNLOAD = `<path ${stroke} d="M12 4v11M7.5 10.5L12 15l4.5-4.5M5 20h14"/>`;

const ROLE: Record<string, string> = {
  TOP: '<path fill="currentColor" d="M3 3h13l-4 4H7v5l-4 4z" opacity=".95"/><path fill="currentColor" opacity=".3" d="M21 21H8l4-4h5v-5l4-4z"/>',
  JUNGLE: '<path fill="currentColor" d="M12 2c-1 4-4 6-4 10 0 3 2 5 4 8 2-3 4-5 4-8 0-4-3-6-4-10zM5 7c0 4 1 7 4 9-1-3-1-6 0-8zM19 7c0 4-1 7-4 9 1-3 1-6 0-8z"/>',
  MIDDLE: '<path fill="currentColor" opacity=".3" d="M3 3h9l-9 9zM21 21h-9l9-9z"/><path fill="currentColor" d="M17 3h4v4L7 21H3v-4z"/>',
  BOTTOM: '<path fill="currentColor" d="M21 21H8l4-4h5v-5l4-4z" opacity=".95"/><path fill="currentColor" opacity=".3" d="M3 3h13l-4 4H7v5l-4 4z"/>',
  SUPPORT: '<path fill="currentColor" d="M9 4h6l-1 3h-4zM4 7h5l2 3-2 2-5-3zM20 7h-5l-2 3 2 2 5-3zM10 11h4l-1 9h-2z"/>',
};
const NO_ROLE = '<circle cx="12" cy="12" r="6" fill="currentColor" opacity=".4"/>';

const Svg = ({ paths }: { paths: string }) => <svg viewBox="0 0 24 24" aria-hidden="true" dangerouslySetInnerHTML={{ __html: paths }} />;

export const NavIcon = ({ name }: { name: string }) => <Svg paths={NAV[name] || ''} />;
export const SearchIcon = () => <Svg paths={SEARCH} />;
export const SideIcon = ({ side }: { side: keyof typeof SIDES }) => <Svg paths={SIDES[side]} />;
export const DownloadIcon = () => <Svg paths={DOWNLOAD} />;
export const RoleIcon = ({ role }: { role: string | null | undefined }) => <Svg paths={(role && ROLE[role]) || NO_ROLE} />;

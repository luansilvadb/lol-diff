// Every image the app takes from the web, all from CommunityDragon: the only host the CSP lets in
// (src-tauri/tauri.conf.json). "latest" follows the live patch.
const LATEST = 'https://raw.communitydragon.org/latest';
const CLIENT = `${LATEST}/plugins/rcp-be-lol-game-data/global/default`;

// Art is filed under the champion id in lower case; checked for every id, these two are not.
const ART_NAMES: Record<string, string> = {
  Hwei: 'hwei/skins/skin0/images/hwei',
  XinZhao: 'xinzhao/skins/base/images/xinzhaorework',
};

// A champion's art, best first: the centred frame of the splash (1280×720), then the splash
// itself (1215×717). The framing on screen counts on these two sizes.
export function champArtUrls(championId: string): string[] {
  const id = championId.toLowerCase();
  const name = ART_NAMES[championId] ?? `${id}/skins/base/images/${id}`;
  return ['centered', 'uncentered'].map((frame) => `${CLIENT}/assets/characters/${name}_splash_${frame}_0.jpg`);
}

// An account's profile icon, best first: the client's copy, then the game's file for the ids the
// client lacks (the default icons 50–78 when checked). The game's files are cropped tighter and
// some are framed, so they only stand in.
export function profileIconUrls(id: number): [string, string] {
  return [`${CLIENT}/v1/profile-icons/${id}.jpg`, `${LATEST}/game/assets/ux/summonericons/profileicon${id}.png`];
}

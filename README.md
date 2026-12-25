# LoL Diff

[![Latest release](https://img.shields.io/github/v/release/luansilvadb/lol-diff)](https://github.com/luansilvadb/lol-diff/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

A Windows app for **League of Legends**: what to pick against your lane opponent and what to buy during the match.

![Draft screen](pages/img/draft.webp)

**[Download](https://luansilvadb.github.io/lol-diff/)**: free, in Brazilian Portuguese and English, updates itself. Windows may warn that the installer is not signed: *More info → Run anyway*.

## What it does

- **Draft:** counter-picks scored from 0 to 100, with the reasons, and a plan for your team. Works by hand without the client too.
- **Build:** items, runes and spells against the enemy team, plus the skill order. Items, runes and spells go to the League client with a button each.
- **Match:** the next item to buy, following what the enemies bought, in the app and in a widget over the game.
- **History:** your matches, kept on your computer. The builds learn from them.
- **Library:** every champion and item, offline, kept on the current patch by itself.

For Summoner's Rift: queues with roles, custom games and the Practice Tool. The widget needs the game in **Borderless** or **Windowed** mode.

## Development

Tauri 2 (Rust), React 19 and TypeScript. Needs Node.js 22.12+, Rust and MSVC; the installer also needs the .NET SDK 8, and publishing the GitHub CLI (`gh auth login`).

```bash
npm install
npm run fetch-data   # the published game data, needed by the tests and the app
npm start            # the app in development
npm test
npm run dist         # the installer, into release/
.\publicar.ps1       # publishes a new version (minor, major, -DryRun)
```

The interface and app logic are in `src/`. The recommendation engine and the robot that looks for new game data every hour and publishes it are in `src-tauri/crates/`. When the robot holds back data that looks wrong, run the *Game data* workflow with `approve` to publish it (broken data is never published). `rollback` takes back a bad release that did go out.

## Legal

LoL Diff isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone
officially involved in producing or managing League of Legends. League of Legends and Riot Games are
trademarks or registered trademarks of Riot Games, Inc.

Game data and images come from Riot's Data Dragon, from the game files extracted by [CommunityDragon](https://www.communitydragon.org) and from [Timmsy1998/lolstaticdata](https://github.com/Timmsy1998/lolstaticdata), a fork of [lolstaticdata](https://github.com/meraki-analytics/lolstaticdata) (© 2020 Meraki Analytics, LLC, MIT License). The source code is under the [MIT License](LICENSE).

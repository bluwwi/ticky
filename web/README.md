# Ticky showcase

The Ticky showcase uses Next.js, React and TypeScript. “Try the sound” has a compact 75% keyboard with 84 keys, including F1–F12 and four arrow keys. Select Mist, Button or Custard, adjust the sound level from 0% to 200%, then type or tap the keys. Playback stays in the browser.

Mouse clicks across the site use Lagoon. The sound level controls both keyboard and mouse playback and starts at 100%. Clicks are quieter on keycaps and sound selectors so you can hear the selected keyboard.

Button uses Kenney’s [interface effect](../assets/packs/effects/CREDITS.md) (CC0). Mist, Custard and Lagoon use recordings from the desktop app. The source export did not include redistribution permission. Check the [sound pack notes](../SOUND_PACKS.md#rebuilding-the-banks) before publishing.

After changing the key order or recordings, run `bun scripts/prepare-sounds.ts` from this folder to rebuild the WAV files in `public/sounds`. Each Mist and Custard key has a 50 ms slot with its release starting at 36 ms. Fn uses the desktop Menu key recording.

## Run locally

From this folder, install the locked dependencies and start Next.js.

```powershell
bun install --frozen-lockfile
bun run dev
```

Then open [http://localhost:3000](http://localhost:3000).

## Production build

```powershell
bun run build
bun run start
```

The release button links to the latest [Ticky GitHub release](https://github.com/bluwwi/ticky/releases/latest).

# Ticky showcase

The one page Ticky product showcase, built with Next.js, React and TypeScript. The page uses Geist Sans from the `geist` package and the Ticky logo and screenshots from the desktop app. It includes keyboard and pointer previews, a local typing test with WPM and accuracy, and sound tuning controls. Preview sounds are synthesized in the browser. Typing-test text remains in the page and is not saved or sent.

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

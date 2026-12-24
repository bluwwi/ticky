# Ticky sound packs

Orange is the default. Choose a board in the sidebar and click keys to try it. The Preview button plays A. The global switch pauses live input sounds. The on-screen keyboard remains available for auditioning samples.

## Controls

- **Keyboard** shows the active output. Automatic follows the Windows default. A pinned device can fall back to the default until it reconnects.
- **Tuning** saves tone, pitch in semitones, stereo width and fast typing smoothing per board. Reset tuning affects the selected board only. At zero width the left and right channels have equal gain.
- **Settings** controls keyboard sounds, releases, mouse buttons and scroll ticks separately. Releases apply to both keys and buttons. Click and scroll styles independently adjust existing Orange samples. Start minimized opens the app minimized on the Windows taskbar.
- **Volume** is shared across boards and starts at 35%. Settings are stored in `%APPDATA%\Ticky\config.toml`.

## Imported keyboard profiles

Each board contains 104 keys with 12 press and 12 release variations per key. The full export supplied separate main and numpad Enter samples. Ticky preserves both mappings. The Quick WAVs folder and the preview tracks are alternate versions of the same material.

| Ticky name | Source profile |
| --- | --- |
| Bamboo | Holy Panda |
| Custard | Cream |
| Eclipse | Ink Black |
| Ember | Gateron Red |
| Glacier | Alps Blue |
| Harbor | Box Navy |
| Lagoon | Turquoise Tealios |
| Mist | Topre |
| Rivet | Buckling Spring |
| Sonata | Akko V3 Piano Pro |
| Velvet | Alpaca |
| Walnut | Keychron K2 Max Brown |

## Rebuilding the banks

The checked-in banks are ready to use. To rebuild them from the local export, run `python tools/import_packs.py "path/to/export"` from the repository root. The importer reads `Index.csv`, `working.md` and `Thockly - All Variations.zip`. Use `--output` to write to a different folder. Each `keys.tkb` stores the unmodified 44.1 kHz mono float sample data alongside key IDs, horizontal positions and frame counts. Ticky reads only the selected bank into memory.

The source export identifies Thockly 1.0.12 and contains no mouse or scroll recordings. Orange provides those samples. Orange's manifest says personal use only. The supplied export does not include redistribution permission. Check rights before publishing the audio or an installer containing it.

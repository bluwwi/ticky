# Ticky sound packs

Choose a sound from either the **Keyboard** or **Mouse & trackpad** dropdown. Each list shows all 73 sounds. Click the device label above a list to switch the preview and tuning controls while keeping its current sound. Both menus start on Orange.

Orange includes dedicated keyboard and mouse recordings. The 12 imported keyboard profiles use different keys for mouse buttons and wheel directions. The other 60 choices are short clips from [Kenney’s Interface Sounds](https://kenney.nl/assets/interface-sounds). See the [effect credits](assets/packs/effects/CREDITS.md).

## Mouse and trackpad

**Mouse & trackpad** uses one sound, tuning profile and pointer volume. Tap and two-finger tap previews play the left and right click sounds. The four arrows preview vertical and horizontal scrolling. Turn **Mouse clicks & trackpad taps** and **Scroll ticks** on or off separately in **Settings**.

Live playback follows the clicks and wheel messages [Windows sends for trackpad input](https://learn.microsoft.com/en-us/windows/win32/input-precisiontouchpad/precision-touchpad-portal). Custom gestures that an app handles directly may not produce a sound.

## Background playback

Closing Ticky with **X**, **Alt+F4** or **More options (⋮) → Hide to tray** keeps the input sounds running for this Windows session. Click the Ticky icon in the notification area or launch Ticky again to reopen the same window. Use **Sounds off** to pause live playback. To stop the process, use **Task Manager → Ticky → End task**.

The on-screen keys move when you click them or type with Ticky focused. Keyboard, mouse and scroll sounds also work over the app window. Preview controls play their assigned sound without an extra mouse click.

## Controls

- **Ctrl+P** or **More options → Preview sound** plays the A key or a left click for the selected device. Click any of the 104 keys, including Home, PgUp, PgDn and the numeric keypad, or use the on-screen mouse to try other inputs. The Sounds switch pauses live input while leaving previews available.
- **Settings → Audio output** routes all sounds to the same endpoint. Automatic follows the Windows default. A pinned device can fall back to the default until it reconnects.
- **Tuning** saves tone, pitch and stereo width separately for each sound on each device. Reset tuning affects only that combination. Fast typing smoothing applies to the keyboard.
- **Settings** has separate switches for keyboard sounds, clicks and taps, and scroll ticks. Release sounds apply to keys and buttons. Click and scroll styles modify the selected mouse sound. Start minimized opens the app minimized on the Windows taskbar.
- **Volume** ranges from 0% to 200% independently for each device. The middle mark on the volume bar is 100%. Use the arrow keys for small steps or Home and End for either limit. New installs start at 35%. Upgrades copy the old shared level to both devices. Above 100%, louder samples may distort. Settings are stored in `%APPDATA%\Ticky\config.toml`.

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

The checked-in banks are ready to use. To rebuild them from the local export, run `python tools/import_packs.py "path/to/export"` from the repository root. The importer reads `Index.csv`, `working.md` and one ZIP file whose name ends in `All Variations.zip`. Use `--output` to write to a different folder. Each `keys.tkb` stores the unmodified 44.1 kHz mono float sample data alongside key IDs, horizontal positions and frame counts. Ticky retains the selected keyboard bank and the samples needed for the selected mouse sound.

The source export contains no mouse or scroll recordings. Orange's manifest says personal use only. The supplied export does not include redistribution permission. Check rights before publishing the audio or an installer containing it.

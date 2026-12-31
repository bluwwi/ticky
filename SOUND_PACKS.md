# Ticky sound packs

Select **Keyboard** or **Mouse & trackpad** on the left, then choose a sound on the right. A fresh [Ticky v1.1 installation](https://github.com/bluwwi/ticky/releases/download/v1.1/Ticky-1.1.0-windows-x64-setup.exe) starts with **Penguin** for the keyboard and **Custard** for the mouse. Upgrades keep existing selections and tuning. If a saved sound is missing, Ticky tries that device's default and then the first available sound.

The full library contains 12 keyboard banks and 59 short [Kenney effects](assets/packs/effects/CREDITS.md). All 71 choices work on both devices. The keyboard menu describes the switch or sound, while the pointer menu keeps its original names. The effects-only installer includes 59 choices and starts on Button Click and Button.

## Mouse and trackpad

**Mouse & trackpad** uses one sound, tuning profile and pointer volume. Click the left or right button, the orange wheel for a middle click, or the two thumb buttons for forward and back. Hover over a button to see its action below the mouse. Tap and two-finger tap previews play the left and right click sounds. The four arrows preview vertical and horizontal scrolling. Turn **Mouse clicks & trackpad taps** and **Scroll ticks** on or off separately in **Settings**.

Live playback follows the clicks and wheel messages [Windows sends for trackpad input](https://learn.microsoft.com/en-us/windows/win32/input-precisiontouchpad/precision-touchpad-portal). Custom gestures that an app handles directly may not produce a sound.

## Background playback

Closing Ticky with **X**, **Alt+F4** or **More options (⋮) → Hide to tray** keeps the input sounds running for this Windows session. Click the Ticky icon in the notification area or launch Ticky again to reopen the same window. Use **Sounds off** to pause live playback. To stop the process, use **More options (⋮) → Quit Ticky**.

The on-screen keys move when you click them or type with Ticky focused. Keyboard, mouse and scroll sounds also work over the app window. Preview controls play their assigned sound without an extra mouse click.

## Controls

- **Ctrl+P** or **More options → Preview sound** plays the A key or a left click for the selected device. Click any of the 68 on-screen keys, or use the mouse preview to try other inputs. Pressing a physical key outside the 65% layout still plays its sound. The Sounds switch pauses live input while leaving previews available.
- **Settings → Audio output** routes all sounds to the same endpoint. Automatic follows the Windows default. A pinned device can fall back to the default until it reconnects.
- **Tuning** saves tone, pitch and stereo width separately for each sound on each device. Reset tuning affects only that combination. Fast typing smoothing reduces overlapping keyboard taps and skips some releases during fast bursts. Turning it off keeps repeated presses at full gain.
- **Settings** has separate switches for keyboard sounds, clicks and taps, and scroll ticks. Release sounds apply to keys and buttons. Click and scroll styles modify the selected mouse sound. Start minimized opens the app minimized on the Windows taskbar.
- **Volume** ranges from 0% to 200% independently for each device. The middle mark on the volume bar is 100%. Use the arrow keys for small steps or Home and End for either limit. New installs start at 35%. Upgrades copy the old shared level to both devices. Ticky adjusts the playback level when loading a sound and keeps the original recordings intact. At 200%, each device requests twice its 100% gain. A shared peak limiter reduces loud transients when sounds overlap. If you previously used 200%, try a lower setting first. Settings are stored in `%APPDATA%\Ticky\config.toml`.

## Imported keyboard profiles

Each board contains 104 keys with 12 press and 12 release variations per key. The full export supplied separate main and numpad Enter samples. Ticky preserves both mappings. The Quick WAVs folder and the preview tracks are alternate versions of the same material.

| Keyboard | Mouse & trackpad | Source profile |
| --- | --- | --- |
| Holy Panda | Bamboo | Holy Panda |
| Cream Linear | Custard | Cream |
| Ink Black | Eclipse | Ink Black |
| Penguin | Ember | Gateron Red |
| Alps Blue | Glacier | Alps Blue |
| Box Navy | Harbor | Box Navy |
| Turquoise Tealios | Lagoon | Turquoise Tealios |
| Topre | Mist | Topre |
| Buckling Spring | Rivet | Buckling Spring |
| Akko Piano Pro | Sonata | Akko V3 Piano Pro |
| Alpaca Linear | Velvet | Alpaca |
| Keychron Brown | Walnut | Keychron K2 Max Brown |

## Rebuilding the banks

The checked-in banks are ready to use. To rebuild them from the local export, run `python tools/import_packs.py "path/to/export"` from the repository root. The importer reads `Index.csv`, `working.md` and one ZIP file whose name ends in `All Variations.zip`. Use `--output` to write to a different folder. Each `keys.tkb` stores the unmodified 44.1 kHz mono float sample data alongside key IDs, horizontal positions and frame counts. Ticky retains the selected keyboard bank and the samples needed for the selected mouse sound.

The source export contains no mouse or scroll recordings. Ticky uses selected key recordings for those actions. The 12 banks are included in Ticky v1.1 with permission. The [Kenney effects](assets/packs/effects/CREDITS.md) are CC0.

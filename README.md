<div align="center">
  <img src="assets/logo/logo.png" width="104" alt="Ticky penguin logo">
  <h1>Ticky</h1>
  <p><strong>Give your laptop keys a mechanical thock and your mouse a click of its own.</strong></p>
  <p>Keyboard, mouse and trackpad sounds for Windows, built with Rust and Slint.</p>
  <p>
    <a href="#run-on-windows">Get started</a> &nbsp;·&nbsp;
    <a href="#try-a-pairing">Try a pairing</a> &nbsp;·&nbsp;
    <a href="SOUND_PACKS.md">Sound library</a> &nbsp;·&nbsp;
    <a href="#shortcuts">Shortcuts</a>
  </p>
</div>

<img src="docs/ticky.png" width="100%" alt="Ticky’s black and orange Sounds tab with Orange on keyboard, Pebble on mouse and trackpad, and the letters T, I, C, K and Y pressed.">

## Try a pairing

Pick **Orange** for the keyboard and **Pebble** for **Mouse & trackpad**. Tap the spacebar to hear the deeper stroke, then click the trackpad preview to try a tap or a two-finger tap. Lower **Pointer volume** until the scroll ticks sit just behind your typing.

Both menus offer the same **73 choices**. Click a label to switch previews. The mouse and trackpad share a sound, tuning and volume, independent of the keyboard.

| Control | Where to find it | Try this |
| --- | --- | --- |
| Keyboard preview | **Sounds** | Type with Ticky in front or click any of the 104 keycaps. Compare the two Enter keys and the numpad. |
| Sound profile | **Tuning** | Adjust tone, pitch and stereo width. Ticky remembers the settings for each sound on each device. |
| Input switches | **Settings** | Keep clicks and taps, turn off scroll ticks or disable release sounds. |
| Playback device | **Settings → Audio output** | Follow the Windows default or select a specific headset or speaker for both devices. |

## Run on Windows

Install [Git](https://git-scm.com/download/win), [Rust](https://rustup.rs/) and the **Desktop development with C++** workload from [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/). Run these commands in PowerShell.

```powershell
git clone https://github.com/bluwwi/ticky.git
cd ticky
cargo run --locked
```

The sound packs come with the repository. For an optimized build, run `cargo build --release --locked`. If you move `target\release\ticky.exe`, copy `assets\packs` next to the executable as a folder named `packs`.

## Shortcuts

| With Ticky focused | Action |
| --- | --- |
| <kbd>Ctrl</kbd> + <kbd>P</kbd> | Preview the selected keyboard or mouse sound |
| <kbd>Ctrl</kbd> + <kbd>S</kbd> | Save settings |
| <kbd>Ctrl</kbd> + <kbd>Q</kbd> | Hide Ticky in the system tray |

**Closing the window keeps sounds running.** Click the penguin in the Windows notification area or launch Ticky again to reopen it. Use **Sounds off** for silence, or choose **Ticky → End task** in Task Manager to stop the app.

<details>
<summary><strong>Settings and troubleshooting</strong></summary>

- **No sound?** Check **Sounds on**, the device switch, and **Settings → Audio output**. Click an on-screen key to test the output independently of live typing.
- **Keys overlap when typing fast?** Turn on **Fast typing smoothing** in **Tuning**.
- **Hearing distortion?** Each volume slider goes up to 200%. Bring it back to the center mark for 100%.
- **Looking for your settings?** Open `%APPDATA%\Ticky\config.toml`.

</details>

<details>
<summary><strong>Sound credits and usage</strong></summary>

The library includes [Orange](assets/packs/orange/pack.toml), [12 keyboard profiles](SOUND_PACKS.md#imported-keyboard-profiles) and [60 interface effects by Kenney](assets/packs/effects/CREDITS.md). Orange is marked for personal use only. The imported profiles came without redistribution permission. Check the [sound pack notes](SOUND_PACKS.md#rebuilding-the-banks) before sharing a build with audio.

The interface uses [Manrope](assets/fonts/OFL.txt) and the [GitHub mark from Octicons](assets/logo/octicons-LICENSE).

</details>

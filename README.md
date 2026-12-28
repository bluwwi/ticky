<p align="center">
  <a href="assets/logo/logo.png"><img src="docs/banner.png" width="100%" alt="Ticky — Keyboard, mouse and trackpad sounds for Windows"></a>
</p>

<p align="center">
  <strong><a href="#run-on-windows">Get started</a></strong> &nbsp; · &nbsp;
  <a href="SOUND_PACKS.md">Sound library</a> &nbsp; · &nbsp;
  <a href="#shortcuts">Shortcuts</a> &nbsp; · &nbsp;
  <a href="#troubleshooting">Troubleshooting</a>
</p>

**Ticky** gives each keystroke, click and scroll a sound. Pick one of **73 sounds** for your keyboard and another for your mouse and trackpad. Adjust their volumes independently, then close the window and keep typing.

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/ticky.png"><img src="docs/ticky.png" width="100%" alt="Ticky’s 104-key keyboard with square keys and orange highlights"></a>
      <br><strong>Keyboard</strong><br>
      Type with Ticky in focus or click any of the 104 keys. Try the spacebar, then compare the two Enter keys.
    </td>
    <td width="50%" valign="top">
      <a href="docs/pointer.png"><img src="docs/pointer.png" width="100%" alt="Mouse buttons, trackpad tap zones and four scroll directions"></a>
      <br><strong>Mouse &amp; trackpad</strong><br>
      Preview clicks, two-finger taps and scrolls. The mouse and trackpad share one sound and volume level.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/tuning.png"><img src="docs/tuning.png" width="100%" alt="Orange sliders for tone, pitch and stereo width"></a>
      <br><strong>Tuning</strong><br>
      Shape the tone, pitch and stereo width. Ticky remembers each sound’s settings separately for keyboard and pointer.
    </td>
    <td width="50%" valign="top">
      <a href="docs/settings.png"><img src="docs/settings.png" width="100%" alt="Two-column Settings grid with audio output, input switches and startup options"></a>
      <br><strong>Settings</strong><br>
      Follow the Windows audio output or pick a headset. Keep taps audible, mute scroll ticks and choose when Ticky starts.
    </td>
  </tr>
</table>

## Run on Windows

Ticky is a native Windows app built with Rust and Slint. To build it from source, install [Git](https://git-scm.com/download/win), [Rust](https://rustup.rs/) and the **Desktop development with C++** workload in [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/). Open PowerShell and run the following commands.

```powershell
git clone https://github.com/bluwwi/ticky.git
cd ticky
cargo run --locked
```

The sound library comes with the repository. For an optimized build, run `cargo build --release --locked`. If you move `target\release\ticky.exe`, copy `assets\packs` next to it as a folder named `packs`.

> [!TIP]
> **Try Orange + Pebble.** Choose **Orange** for the keyboard and **Pebble** for the mouse and trackpad. Press the spacebar a few times, then lower **Pointer volume** until the scroll ticks sit just behind your typing.

## Shortcuts

With Ticky in focus, use these shortcuts to preview, save and hide the window.

| Preview selected sound | Save settings | Hide to tray |
| :---: | :---: | :---: |
| <kbd>Ctrl</kbd> + <kbd>P</kbd> | <kbd>Ctrl</kbd> + <kbd>S</kbd> | <kbd>Ctrl</kbd> + <kbd>Q</kbd> |

**Closing the window keeps Ticky running.** Click the penguin in the Windows notification area or launch Ticky again to reopen it. Use **Sounds off** to pause live playback. To stop the app, select **Ticky → End task** in Task Manager.

## Troubleshooting

<details>
<summary><strong>I can hear previews, but typing is silent</strong></summary>

Check **Sounds on** in the header and **Keyboard** in Settings. For clicks or taps, enable **Mouse clicks &amp; trackpad taps**. Scroll ticks have a separate switch.

</details>

<details>
<summary><strong>My headset is silent or the wrong speakers play</strong></summary>

Open **Settings → Audio output**. Choose your headset directly or select **Automatic (Windows)** to follow the system default. If a selected device disconnects, Ticky can use the default until it reconnects.

</details>

<details>
<summary><strong>Fast typing sounds crowded or distorted</strong></summary>

Enable **Fast typing smoothing** under Tuning. If loud sounds break up, bring the volume back to the middle mark at 100%. Each slider goes up to 200%.

</details>

<details>
<summary><strong>Where are my settings and sound packs?</strong></summary>

Settings live in `%APPDATA%\Ticky\config.toml`. Choose **More options → Open packs folder** to find the sounds. See the [sound pack guide](SOUND_PACKS.md) for the profile list and bank format.

</details>

## Credits

The library combines [Orange](assets/packs/orange/pack.toml), [12 keyboard profiles](SOUND_PACKS.md#imported-keyboard-profiles) and [60 interface effects by Kenney](assets/packs/effects/CREDITS.md). Orange is marked for personal use only. The imported profiles came without redistribution permission. Read the [sound pack notes](SOUND_PACKS.md#rebuilding-the-banks) before sharing a build with audio.

Ticky uses [Geist Sans](assets/fonts/Geist-OFL.txt) and the [GitHub mark from Octicons](assets/logo/octicons-LICENSE).

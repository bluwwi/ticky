<p align="center">
  <a href="assets/logo/logo.png"><img src="docs/banner.png" width="100%" alt="Ticky — Keyboard, mouse and trackpad sounds for Windows"></a>
</p>

<p align="center">
  <strong><a href="https://github.com/bluwwi/ticky/releases/download/v1.1/Ticky-1.1.0-windows-x64-setup.exe">Download v1.1 for Windows x64</a></strong> &nbsp; &middot; &nbsp;
  <a href="https://github.com/bluwwi/ticky/releases/tag/v1.1">Release notes</a> &nbsp; · &nbsp;
  <a href="SOUND_PACKS.md">Sound library</a> &nbsp; · &nbsp;
  <a href="#shortcuts">Shortcuts</a> &nbsp; · &nbsp;
  <a href="#troubleshooting">Troubleshooting</a>
</p>

**Ticky** gives each keystroke, click and scroll a sound. The Windows installer includes **71 sounds**. Choose one for your keyboard and another for your mouse and trackpad. Adjust their volumes independently, then close the window and keep typing.

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/ticky.png"><img src="docs/ticky.png" width="100%" alt="Ticky’s compact 68-key keyboard with orange highlights"></a>
      <br><strong>Keyboard</strong><br>
      Try the 65% keyboard with arrow keys and a navigation column. Your physical function keys and numpad still play sounds.
    </td>
    <td width="50%" valign="top">
      <a href="docs/pointer.png"><img src="docs/pointer.png" width="100%" alt="Mouse buttons, trackpad tap zones and four scroll directions"></a>
      <br><strong>Mouse &amp; trackpad</strong><br>
      Preview clicks, two-finger taps and scrolls. The mouse and trackpad share one sound and volume level.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/tuning.png"><img src="docs/tuning.png" width="100%" alt="Sliders for tone, pitch and stereo width"></a>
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

## Install on Windows

[**Download Ticky-1.1.0-windows-x64-setup.exe**](https://github.com/bluwwi/ticky/releases/download/v1.1/Ticky-1.1.0-windows-x64-setup.exe) &nbsp; &middot; &nbsp; [SHA-256 checksum](https://github.com/bluwwi/ticky/releases/download/v1.1/Ticky-1.1.0-windows-x64-setup.exe.sha256) &nbsp; &middot; &nbsp; [v1.1 release notes](https://github.com/bluwwi/ticky/releases/tag/v1.1)

1. If Ticky is already running, open it from the system tray and choose **More options (⋮) → Quit Ticky**. Closing the window keeps it running.
2. Run the unsigned Windows x64 installer. It adds Ticky to the Start menu and installs the app in `%LOCALAPPDATA%\Programs\Ticky` for your account. You can choose whether to start Ticky with Windows.
3. Open **Ticky** and press **Ctrl+P** to preview the selected sound. New installs start with **Penguin** on the keyboard and **Custard** on the mouse and trackpad.

> [!TIP]
> Playback is louder in v1.1. Upgrades keep your saved volumes, so if you used 200%, turn down both sliders before updating. New installs start at 35%.

<details>
<summary>Verify your download in PowerShell</summary>

From the download folder, run the following command and compare the hash with the [published checksum](https://github.com/bluwwi/ticky/releases/download/v1.1/Ticky-1.1.0-windows-x64-setup.exe.sha256).

```powershell
Get-FileHash .\Ticky-1.1.0-windows-x64-setup.exe -Algorithm SHA256
```

</details>

## Build from source

Ticky is a native Windows app built with Rust and Slint. To build it from source, install [Git](https://git-scm.com/download/win), [Rust](https://rustup.rs/) and the **Desktop development with C++** workload in [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/). Open PowerShell and run the following commands.

```powershell
git clone https://github.com/bluwwi/ticky.git
cd ticky
cargo run --locked
```

To build the Windows installer and check its contents, follow the [packaging instructions](installer/README.md). The release source archive includes the same 12 keyboard banks and 59 effects as the installer.

Ticky embeds a Latin subset of [Geist](https://github.com/google/fonts/tree/main/ofl/geist) for the interface and [Geist Mono](https://github.com/vercel/geist-font) for the wordmark, key legends, device captions and numeric values. Both fonts are included under the [SIL Open Font License](assets/fonts/Geist-OFL.txt).

## Shortcuts

With Ticky in focus, use these shortcuts to preview, save and hide the window.

| Preview selected sound | Save settings | Hide to tray |
| :---: | :---: | :---: |
| <kbd>Ctrl</kbd> + <kbd>P</kbd> | <kbd>Ctrl</kbd> + <kbd>S</kbd> | <kbd>Ctrl</kbd> + <kbd>Q</kbd> |

**Closing the window keeps Ticky running.** Click the penguin in the Windows notification area or launch Ticky again to reopen it. Use **Sounds off** to pause live playback. To exit completely, choose **More options (⋮) → Quit Ticky**. Quit before upgrading or removing the app from Windows Settings.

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

Enable **Fast typing smoothing** under Tuning to reduce overlapping taps. For quieter playback, start at 35% and raise each slider separately. The middle mark is 100% and the upper limit is 200%.

</details>

<details>
<summary><strong>Where are my settings and sound packs?</strong></summary>

Settings live in `%APPDATA%\Ticky\config.toml`. Choose **More options → Open packs folder** to find the sounds. See the [sound pack guide](SOUND_PACKS.md) for the profile list and bank format.

</details>

## Credits

The sound library pairs [12 keyboard profiles](SOUND_PACKS.md#imported-keyboard-profiles) with [59 interface effects by Kenney](assets/packs/effects/CREDITS.md).

Ticky uses [Geist Sans and Geist Mono](assets/fonts/Geist-OFL.txt) and the [GitHub mark from Octicons](assets/logo/octicons-LICENSE).

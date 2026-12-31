# Windows installer

Ticky installs for the current account under `%LOCALAPPDATA%\Programs\Ticky`. The installer adds a Start menu shortcut and an entry in Windows Settings under Installed apps. Startup is optional and defaults to off on a fresh install. Uninstall removes the files bundled with this version and preserves user-added packs and preferences.

## Build

Use Windows x64 with the Rust MSVC toolchain, Visual Studio C++ Build Tools, the Windows SDK and NSIS 3. The packaging script reads the version from `Cargo.toml`, compiles the application icon and version resource, builds the locked Rust release, and copies the required MSVC runtime from the Visual Studio redist folder. The first release used NSIS 3.13.

From the repository root, run the following in PowerShell. If NSIS is on your PATH, omit the `-MakeNSIS` argument.

```powershell
.\tools\build-installer.ps1 -MakeNSIS 'C:\Program Files (x86)\NSIS\makensis.exe'
.\tools\test-installer.ps1
```

The build writes a versioned, unsigned x64 setup executable and its SHA-256 checksum to `dist`. The test extracts that executable into a fresh directory under `target` without registering the app or launching it. It checks file hashes, version metadata, the number of sound clips and the runtime. To check the interactive wizard, startup setting and removal, use a separate Windows test account.

## Installer contents

The [v1.1 installer](https://github.com/bluwwi/ticky/releases/download/v1.1/Ticky-1.1.0-windows-x64-setup.exe) includes 12 keyboard banks, 59 effects, the effects credits and the Geist and Octicons licenses. Fresh installs use Penguin for the keyboard and Custard for the mouse and trackpad.

For a smaller build with only the 59 Kenney effects, pass `-EffectsOnly` to both commands. It produces a separate `*-effects-only-setup.exe` installer.

## Publish a release

Keep the desktop version in `Cargo.toml` and `Cargo.lock` in sync with `web/package.json`. Ticky v1.1 uses version `1.1.0` and tag `v1.1`. Run `cargo test --locked` and the installer check above. Attach `Ticky-1.1.0-windows-x64-setup.exe` and `Ticky-1.1.0-windows-x64-setup.exe.sha256` to the release at the tested commit. Check the download against the checksum before sharing the link.

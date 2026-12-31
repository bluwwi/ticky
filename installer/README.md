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

The default personal build includes 12 keyboard banks and 59 effects. Its filename ends in `*-personal-setup.exe`. Fresh installations start with Penguin on the keyboard and Custard on the mouse. Keep this build local unless you have redistribution permission for the imported recordings.

For a package with just the 59 Kenney effects, pass `-EffectsOnly` to both commands above. This variant also works from a release source archive without the banks. Both builds include the effects credits, Geist font license and Octicons license.

Run `cargo test --locked` in a full checkout before release. Tests that check development recordings require those optional packs. The exported release sources omit them. Verify the release tag points to the tested commit, then attach the installer and matching checksum to the same GitHub release.

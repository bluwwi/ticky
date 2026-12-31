# Run from PowerShell on Windows x64 with Rust MSVC, the Windows SDK and NSIS 3.
param([string]$MakeNSIS = 'makensis.exe', [switch]$EffectsOnly)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    $version = (Select-String -Path Cargo.toml -Pattern '^version = "(\d+\.\d+\.\d+)"$').Matches[0].Groups[1].Value
    if (!$version) { throw 'Missing package version' }
    if (!(rustc -vV | Select-String '^host: x86_64-pc-windows-msvc$')) { throw 'Use the x64 Windows MSVC toolchain' }
    $compiler = (Get-Command $MakeNSIS).Source
    $rc = Get-ChildItem 'C:\Program Files (x86)\Windows Kits\10\bin\*\x64\rc.exe' | Sort-Object FullName -Descending | Select-Object -First 1
    $vs = Get-ChildItem 'C:\Program Files*\Microsoft Visual Studio\*\*\VC\Tools\MSVC\*\bin\Hostx64\x64\dumpbin.exe' | Sort-Object FullName -Descending | Select-Object -First 1
    if (!$rc -or !$vs) { throw 'Install the Windows SDK and MSVC Build Tools' }
    $package = New-Item -ItemType Directory -Force -Path target\package
    New-Item -ItemType Directory -Force -Path dist | Out-Null
    # Include the resource hash in the linker argument so Cargo relinks on icon or version changes.
    @(
        ('#define TICKY_VERSION "{0}"' -f $version)
        ('#define TICKY_VERSION_TUPLE {0},0' -f $version.Replace('.', ','))
        '#include "ticky.rc"'
    ) | Set-Content target\package\version.rc -Encoding Ascii
    & $rc.FullName /nologo /i installer /fo target\package\ticky.res target\package\version.rc
    if ($LASTEXITCODE) { throw 'Windows resource compilation failed' }
    $resource = Join-Path $package.FullName ((Get-FileHash target\package\ticky.res).Hash + '.res')
    Copy-Item -LiteralPath target\package\ticky.res -Destination $resource -Force
    cargo rustc --locked --release --bin ticky --target-dir target -- -C "link-arg=$resource"
    if ($LASTEXITCODE) { throw 'Release build failed' }

    $exe = Get-Item target\release\ticky.exe
    if ($exe.VersionInfo.ProductVersion -ne $version) { throw 'Unexpected executable version' }
    $payload = [ordered]@{
        'ticky.exe' = $exe.FullName
        'licenses\Geist-OFL.txt' = 'assets\fonts\Geist-OFL.txt'
        'licenses\octicons-LICENSE.txt' = 'assets\logo\octicons-LICENSE'
        'assets\packs\effects\library.toml' = 'assets\packs\effects\library.toml'
        'assets\packs\effects\CREDITS.md' = 'assets\packs\effects\CREDITS.md'
    }
    # Only include clips explicitly named in the CC0 effects catalog.
    $clips = Select-String -Path assets\packs\effects\library.toml -Pattern '^id = "([a-z0-9_]+)"$'
    if ($clips.Count -ne 59) { throw 'Expected 59 catalog effects' }
    foreach ($clip in $clips) {
        $file = 'assets\packs\effects\' + $clip.Matches[0].Groups[1].Value + '.wav'
        $payload.Add($file, $file)
    }
    $soundCount = $clips.Count
    $setupName = "Ticky-$version-windows-x64-setup.exe"
    $packDirs = @()
    if ($EffectsOnly) {
        $setupName = "Ticky-$version-windows-x64-effects-only-setup.exe"
    } else {
        $banks = @('bamboo', 'custard', 'eclipse', 'ember', 'glacier', 'harbor',
                   'lagoon', 'mist', 'rivet', 'sonata', 'velvet', 'walnut')
        foreach ($bank in $banks) {
            $packDirs += "assets\packs\$bank"
            foreach ($name in 'pack.toml', 'keys.tkb') {
                $file = "assets\packs\$bank\$name"
                $payload.Add($file, $file)
            }
        }
        $soundCount += $banks.Count
    }
    $imports = & $vs.FullName /nologo /dependents $exe.FullName
    if ($LASTEXITCODE) { throw 'Could not inspect dependencies' }
    foreach ($line in $imports) {
        if ($line.Trim() -match '^(vcruntime140(_1)?|msvcp140)\.dll$') {
            $dll = $line.Trim().ToLowerInvariant()
            $runtime = Get-ChildItem "C:\Program Files*\Microsoft Visual Studio\*\*\VC\Redist\MSVC\*\x64\Microsoft.VC*.CRT\$dll" |
                Sort-Object { $_.VersionInfo.FileVersionRaw } -Descending | Select-Object -First 1
            if (!$runtime) { throw "MSVC redistributable missing: $dll" }
            $payload[$dll] = $runtime.FullName
        }
    }

    # Generate matching install and removal lists. Leave all user-added files alone.
    $install = @('!macro InstallFiles')
    $remove = @('!macro RemoveFiles')
    foreach ($path in $payload.Keys) {
        $source = (Get-Item -LiteralPath $payload[$path]).FullName
        $install += '  SetOutPath "$INSTDIR\' + (Split-Path -Parent $path) + '"'
        $install += '  File "/oname=' + (Split-Path -Leaf $path) + '" "' + $source + '"'
        $remove += '  Delete "$INSTDIR\' + $path + '"'
    }
    foreach ($dir in $packDirs) {
        $remove += '  RMDir "$INSTDIR\' + $dir + '"'
    }
    ($install + '!macroend' + $remove + '!macroend') | Set-Content target\package\files.nsh -Encoding UTF8
    & $compiler /V2 "/DAPP_VERSION=$version" "/DSETUP_NAME=$setupName" "/DSOUND_COUNT=$soundCount" installer\ticky.nsi
    if ($LASTEXITCODE) { throw 'NSIS compilation failed' }
    $setup = Get-Item "dist\$setupName"
    $hash = (Get-FileHash -LiteralPath $setup.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  $($setup.Name)" | Set-Content -Encoding Ascii -Path ($setup.FullName + '.sha256')
    Write-Output "Built $($setup.FullName) ($($payload.Count) files)"
    Write-Output "SHA-256: $hash"
} finally {
    Pop-Location
}

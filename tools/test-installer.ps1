# Check the shipping installer without changing Start menu entries, startup or settings.
param([switch]$EffectsOnly)
$ErrorActionPreference = 'Stop'
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    $version = (Select-String -Path Cargo.toml -Pattern '^version = "(\d+\.\d+\.\d+)"$').Matches[0].Groups[1].Value
    $suffix = if ($EffectsOnly) { 'effects-only-setup' } else { 'setup' }
    $setup = Get-Item "dist\Ticky-$version-windows-x64-$suffix.exe"
    $hash = (Get-FileHash $setup.FullName).Hash.ToLowerInvariant()
    if ((Get-Content ($setup.FullName + '.sha256')) -ne "$hash  $($setup.Name)") { throw 'Setup checksum mismatch' }
    if ($setup.VersionInfo.ProductVersion -ne $version) { throw 'Wrong setup version' }

    $dir = New-Item -ItemType Directory -Path ("target\check-install-" + [guid]::NewGuid())
    # NSIS requires /D to be the last argument, without quotes.
    $process = Start-Process -FilePath $setup.FullName -WindowStyle Hidden -PassThru -Wait -ArgumentList "/S /EXTRACTONLY /D=$($dir.FullName)"
    if ($process.ExitCode) { throw "Setup returned $($process.ExitCode)" }
    $files = Get-ChildItem $dir.FullName -File -Recurse
    $expected = [ordered]@{
        'ticky.exe' = 'target\release\ticky.exe'
        'licenses\Geist-OFL.txt' = 'assets\fonts\Geist-OFL.txt'
        'licenses\octicons-LICENSE.txt' = 'assets\logo\octicons-LICENSE'
    }
    foreach ($file in Get-ChildItem assets\packs\effects -File) {
        $name = 'assets\packs\effects\' + $file.Name
        $expected[$name] = $file.FullName
    }
    if (!$EffectsOnly) {
        $banks = Get-ChildItem assets\packs\*\keys.tkb -File
        if ($banks.Count -ne 12) { throw 'Expected 12 keyboard banks in the checkout' }
        foreach ($bank in $banks) {
            $folder = "assets\packs\$($bank.Directory.Name)"
            $expected["$folder\keys.tkb"] = $bank.FullName
            $expected["$folder\pack.toml"] = "$folder\pack.toml"
        }
    }
    foreach ($name in $expected.Keys) {
        $path = Join-Path $dir.FullName $name
        if ((Get-FileHash -LiteralPath $path).Hash -ne (Get-FileHash -LiteralPath $expected[$name]).Hash) {
            throw "Installed file mismatch: $name"
        }
    }
    $runtime = Get-Item (Join-Path $dir.FullName 'vcruntime140.dll')
    $runtimeLine = Select-String -Path target\package\files.nsh -Pattern '^  File "/oname=vcruntime140.dll" "(.+)"$'
    $runtimeSource = $runtimeLine.Matches[0].Groups[1].Value
    if ((Get-FileHash $runtime.FullName).Hash -ne (Get-FileHash -LiteralPath $runtimeSource).Hash) {
        throw 'MSVC runtime mismatch'
    }
    if ($files.Count -ne ($expected.Count + 1)) { throw 'Unexpected files in installer' }
    $effects = Get-ChildItem (Join-Path $dir.FullName 'assets\packs\effects') -Filter '*.wav' -File
    if ($effects.Count -ne 59) { throw 'Unexpected effects count' }
    if ((Get-Item (Join-Path $dir.FullName 'ticky.exe')).VersionInfo.ProductVersion -ne $version) {
        throw 'Wrong app version'
    }
    $packs = @(Get-ChildItem -Path "$($dir.FullName)\assets\packs\*\pack.toml" -File)
    if (!$EffectsOnly) {
        if ($packs.Count -ne 12) { throw 'Expected all 12 keyboard banks' }
        $base = Join-Path $dir.FullName 'assets\packs'
        if (!(Select-String -LiteralPath "$base\ember\pack.toml" -Pattern '^keyboard_name = "Penguin"$' -Quiet) -or
            !(Select-String -LiteralPath "$base\custard\pack.toml" -Pattern '^name = "Custard"$' -Quiet)) {
            throw 'Default sound names do not match the release'
        }
    }
    Write-Output "Verified $($files.Count) files, including 59 effects, $($packs.Count) packs and $($runtime.Name), in $($dir.FullName)"
} finally {
    Pop-Location
}

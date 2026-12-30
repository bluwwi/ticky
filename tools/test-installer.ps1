# Check the shipping installer without changing Start menu entries, startup or settings.
$ErrorActionPreference = 'Stop'
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    $version = (Select-String -Path Cargo.toml -Pattern '^version = "(\d+\.\d+\.\d+)"$').Matches[0].Groups[1].Value
    $setup = Get-Item "dist\Ticky-$version-windows-x64-setup.exe"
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
    if (($files | Where-Object Extension -eq '.wav').Count -ne 60) { throw 'Unexpected sound count' }
    if ((Get-Item (Join-Path $dir.FullName 'ticky.exe')).VersionInfo.ProductVersion -ne $version) {
        throw 'Wrong app version'
    }
    Write-Output "Verified $($files.Count) files, including 60 WAV clips and $($runtime.Name), in $($dir.FullName)"
} finally {
    Pop-Location
}

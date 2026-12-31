# Run from the repository root in PowerShell 7 on Windows x64.
[CmdletBinding()]
param([Parameter(Mandatory)][ValidateSet('Check','Package','Verify')][string]$Stage,
      [string]$ReleaseTag, [switch]$UnsignedTest)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$base = 'apps/mod-studio/src-tauri'
$target = "$base/target/release"
$config = Get-Content "$base/tauri.conf.json" -Raw | ConvertFrom-Json
$version = $config.version
$exe = 'darkest-mod-studio.exe'
$setup = 'Darkest-Mod-Studio-x64-setup.exe'
if ($version -cnotmatch '^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$' -or
    ($ReleaseTag -and $ReleaseTag -cne "v$version")) { throw "Expected v$version" }
if ($UnsignedTest -and ($Stage -ne 'Package' -or $ReleaseTag)) { throw 'Invalid test mode' }

# Keep a permanent, version-specific copy of the player-facing release notes.
$notesPath = "release/notes/v$version.md"
$notes = Get-Content -LiteralPath $notesPath -Raw -Encoding utf8
foreach ($heading in @('中文更新说明', 'English release notes')) {
    if (!$notes -or $notes -notmatch "(?m)^## $heading[ \t]*\r?\n(?:\s*### [^\r\n]+\r?\n)?\s*[^#\s]") {
        throw "Missing $heading in $notesPath"
    }
}

function Confirm-Binary([string]$Path, [bool]$Signed) {
    $file = Get-Item -LiteralPath $Path
    if ($file.VersionInfo.ProductName -cne 'Darkest Mod Studio' -or
        $file.VersionInfo.ProductVersion -cne $version) { throw "Incorrect metadata on $Path" }
    $sig = Get-AuthenticodeSignature -LiteralPath $file.FullName
    if (!$Signed) {
        if ($sig.Status -ne 'NotSigned') { throw "Expected unsigned input $Path" }
        return
    }
    if ($sig.Status -ne 'Valid' -or !$sig.TimeStamperCertificate -or
        $sig.SignerCertificate.GetNameInfo('SimpleName', $false) -cne 'SignPath Foundation') {
        throw "Expected a valid timestamped SignPath Foundation signature on $Path"
    }
}

function Confirm-Payload([string]$Installer, [string]$Payload) {
    $tmp = New-Item -Type Directory -Path (Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid()))
    try {
        & 7z.exe e -y "-o$tmp" $Installer $exe | Out-Null
        if ((Get-FileHash "$tmp/$exe").Hash -ne (Get-FileHash $Payload).Hash) {
            throw 'NSIS payload differs from the expected application'
        }
    } finally {
        if (Test-Path -LiteralPath "$tmp/$exe") { Remove-Item -LiteralPath "$tmp/$exe" }
        [IO.Directory]::Delete($tmp.FullName)
    }
}

switch ($Stage) {
    Check {
        if ((Get-Content package.json -Raw | ConvertFrom-Json).version -cne $version) {
            throw "Update package.json to match $version"
        }
        $pkg = (cargo metadata --format-version 1 --locked --no-deps --manifest-path "$base/Cargo.toml" |
            ConvertFrom-Json).packages | Where-Object name -eq 'darkest-mod-studio'
        if ($pkg.version -cne $version) { throw 'Cargo version mismatch' }
        if ($ReleaseTag) {
            git merge-base --is-ancestor HEAD origin/main
            if ($LASTEXITCODE -ne 0) { throw 'Release commit must be on main' }
        }
        if ($env:GITHUB_OUTPUT) { "version=$version" >> $env:GITHUB_OUTPUT }
    }
    Package {
        # Tauri patches the executable for NSIS. Sign AFTER that patch, then
        # re-run the same installer recipe with only the payload path changed.
        $recipe = Resolve-Path "$target/nsis/x64/installer.nsi"
        $dir = Split-Path $recipe
        $text = [IO.File]::ReadAllText($recipe)
        $original = (Resolve-Path "$target/$exe").Path
        $payload = if ($UnsignedTest) { $original } else { (Resolve-Path "signed-app/$exe").Path }
        Confirm-Binary $payload (!$UnsignedTest)
        $define = '!define MAINBINARYSRCPATH "' + $original + '"'
        if (!$text.Contains($define) -or !$text.Contains('File "$' + '{MAINBINARYSRCPATH}"')) {
            throw 'Tauri NSIS recipe changed. Review before signing.'
        }
        $include = [regex]::Match($text,'(?m)^!define ADDITIONALPLUGINSPATH "([^"]+)"').Groups[1].Value
        $nsis = [IO.Path]::GetFullPath((Join-Path $include '../../../makensis.exe'))
        if ($nsis -notmatch '\\tauri\\NSIS(-[\d.]+)?\\makensis\.exe$') { throw 'Unexpected NSIS path' }
        $text = $text.Replace($define, '!define MAINBINARYSRCPATH "' + $payload + '"')
        $dest = if ($UnsignedTest) { 'preview' } else { 'to-sign' }
        New-Item -ItemType Directory -Force -Path $dest | Out-Null
        $output = Join-Path (Resolve-Path $dest) $setup
        $text = $text.Replace('!define OUTFILE "nsis-output.exe"', '!define OUTFILE "' + $output + '"')
        $script = Join-Path $dir "release-$dest.nsi"
        [IO.File]::WriteAllText($script, $text)
        & $nsis /V2 /INPUTCHARSET UTF8 $script
        Confirm-Binary $output $false
        Confirm-Payload $output $payload
    }
    Verify {
        Confirm-Binary "signed-app/$exe" $true
        Confirm-Binary "signed-installer/$setup" $true
        Confirm-Payload "signed-installer/$setup" "signed-app/$exe"
        New-Item -Type Directory -Path publish | Out-Null
        $name = "Darkest-Mod-Studio-$version-x64-setup.exe"
        Copy-Item -LiteralPath "signed-installer/$setup" -Destination "publish/$name"
        $hash = (Get-FileHash "publish/$name" -Algorithm SHA256).Hash.ToLowerInvariant()
        "$hash  $name" | Set-Content publish/SHA256SUMS.txt -Encoding ascii
    }
}

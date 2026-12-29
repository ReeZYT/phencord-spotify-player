# install.cmd and uninstall.cmd both run this
#
# install:   puts phencord.dll with the player in place and tells phencord to
#            get its updates from my repo, where every version has the player
# uninstall: updates come from phencord again, and so does its own dll
param(
    [switch]$Uninstall,
    # for the tests
    [string]$Root = $env:LOCALAPPDATA,
    [switch]$NoWait
)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue' # the bar makes downloads super slow
[Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

$mine = 'ReeZYT/phencord-spotify-player'
$original = 'aerosstube/phencord'
$config = Join-Path $Root 'Phencord/config.json'
$bin = Join-Path $Root 'Phencord/bin/phencord.dll'
$utf8 = New-Object Text.UTF8Encoding $false # phencord can't read a BOM

function Stop-Here($text) {
    Write-Host $text -ForegroundColor Red
    exit 1
}

# every phencord.dll says which version it is, and mine knows the player
function Read-Dll($path) {
    $text = [Text.Encoding]::GetEncoding(28591).GetString([IO.File]::ReadAllBytes($path))
    $stamp = [regex]::Match($text, 'phencord-build\[([0-9A-Za-z.-]+) ')
    [pscustomobject]@{
        Path      = $path
        Version   = $stamp.Groups[1].Value
        HasPlayer = $text.Contains('hideWhenPaused')
    }
}

# the folders with a discord that phencord is in
function Find-Dlls {
    $folders = @('Phencord/phoenix', 'DiscordPhoenix', 'DiscordDevelopment') | ForEach-Object { Join-Path $Root $_ }
    $folders += Get-ChildItem (Join-Path $Root 'DiscordDevelopment') -Directory -Filter 'app-*' -ErrorAction SilentlyContinue | ForEach-Object FullName
    $folders | ForEach-Object { [IO.Path]::GetFullPath((Join-Path $_ 'phencord.dll')) } |
        Where-Object { Test-Path -LiteralPath $_ } | ForEach-Object { Read-Dll $_ }
}

function Wait-ForDiscord($dlls) {
    while ($true) {
        $folders = $dlls | ForEach-Object { (Split-Path $_.Path) + '\' }
        $open = Get-Process | Where-Object {
            $exe = $_.Path
            $exe -and ($folders | Where-Object { $exe.StartsWith($_, [StringComparison]::OrdinalIgnoreCase) })
        }
        if (-not $open) { return }
        if ($NoWait) { Stop-Here 'Discord is still running.' }
        Read-Host 'Discord is still running. Quit it completely (tray icon too) and press Enter' | Out-Null
    }
}

# all or nothing: with two discords the second one could fail
function Set-Dll($dlls, $new) {
    foreach ($dll in $dlls) { Copy-Item -LiteralPath $new -Destination "$($dll.Path).new" -Force }
    foreach ($dll in $dlls) {
        Move-Item -LiteralPath "$($dll.Path).new" -Destination $dll.Path -Force
        # left over from my first installer
        $folder = Split-Path $dll.Path
        Remove-Item (Join-Path $folder 'phencord.dll.original'), (Join-Path $folder 'spotifyplayer.txt') -Force -ErrorAction SilentlyContinue
        Write-Host "  $($dll.Path)"
    }
    # that one also swapped phencord's spare copy, which nothing needs
    if (Test-Path -LiteralPath "$bin.original") { Move-Item -LiteralPath "$bin.original" -Destination $bin -Force }
}

# only touches this one value, the rest of the file stays as it is
function Set-UpdateSource($repo) {
    if (-not (Test-Path -LiteralPath $config)) {
        [IO.File]::WriteAllText($config, "{`n  `"updates`": {`n    `"github_repo`": `"$repo`"`n  }`n}`n", $utf8)
        return
    }
    $text = [IO.File]::ReadAllText($config)
    $line = [regex]'("github_repo"\s*:\s*")[^"]*(")'
    if ($line.IsMatch($text)) {
        $text = $line.Replace($text, "`${1}$repo`${2}", 1)
    } elseif ($text -match '"updates"\s*:\s*\{\s*"') {
        $text = ([regex]'("updates"\s*:\s*\{)').Replace($text, "`${1}`n    `"github_repo`": `"$repo`",", 1)
    } else {
        Stop-Here "Couldn't find the update settings in $config"
    }
    [IO.File]::WriteAllText($config, $text, $utf8)
}

function Get-OriginalDll($version, $folder) {
    $base = "https://github.com/$original/releases/download/v$version"
    $name = 'phencord-windows-x86_64.zip'
    $zip = Join-Path $folder $name
    Invoke-WebRequest "$base/$name" -OutFile $zip -UseBasicParsing
    Invoke-WebRequest "$base/checksums.sha256" -OutFile "$zip.sha256" -UseBasicParsing
    $hash = (Get-FileHash $zip -Algorithm SHA256).Hash
    if (-not (Select-String -LiteralPath "$zip.sha256" -Pattern "^$hash\s+\*?$([regex]::Escape($name))$")) {
        throw 'the download is broken, try again'
    }
    Expand-Archive -LiteralPath $zip -DestinationPath $folder
    (Get-ChildItem $folder -Recurse -Filter 'phencord.dll' | Select-Object -First 1).FullName
}

$dlls = @(Find-Dlls)
if (-not $dlls) { Stop-Here 'Phencord not found. Get it here first: https://phencord.com/install/' }

if ($Uninstall) {
    Wait-ForDiscord $dlls
    $temp = Join-Path ([IO.Path]::GetTempPath()) "phencord-$PID"
    New-Item $temp -ItemType Directory -Force | Out-Null
    try {
        foreach ($group in $dlls | Where-Object HasPlayer | Group-Object Version) {
            Write-Host "Getting the original Phencord $($group.Name)"
            $folder = Join-Path $temp $group.Name
            New-Item $folder -ItemType Directory -Force | Out-Null
            Set-Dll $group.Group (Get-OriginalDll $group.Name $folder)
        }
    } catch {
        Stop-Here "Didn't work: $_"
    } finally {
        Remove-Item $temp -Recurse -Force -ErrorAction SilentlyContinue
    }
    Set-UpdateSource $original
    # spotify's player and its login, if it was turned on
    foreach ($folder in 'Phencord/plugin-data/spotify-player', 'Phencord/spotify-player') {
        Remove-Item (Join-Path $Root $folder) -Recurse -Force -ErrorAction SilentlyContinue
    }
    Write-Host 'Done, this is the original Phencord again.' -ForegroundColor Green
    exit
}

$new = Join-Path $PSScriptRoot 'phencord.dll'
if (-not (Test-Path -LiteralPath $new)) { Stop-Here 'phencord.dll is missing. Unzip everything first.' }
$version = (Read-Dll $new).Version
$other = $dlls | Where-Object { $_.Version -ne $version } | Select-Object -First 1
if ($other) {
    Stop-Here "You have Phencord $($other.Version), but this build is for $version. Nothing was changed.`nGet the right one: https://github.com/$mine/releases"
}
Wait-ForDiscord $dlls
Write-Host "Installing the player for Phencord $version"
try { Set-Dll $dlls $new } catch { Stop-Here "Didn't work: $_" }
Set-UpdateSource $mine
Write-Host 'Done.' -ForegroundColor Green
Write-Host 'Start Discord and turn it on: User Settings > Phencord Settings > Plugins > SpotifyPlayer'
Write-Host "From now on Phencord gets its updates from github.com/$mine, always with the player in them."

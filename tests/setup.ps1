# plays through setup.ps1 with made up phencord folders
param([string]$Shell = 'powershell')
$ErrorActionPreference = 'Stop'
$setup = Join-Path (Split-Path $PSScriptRoot) 'setup'
# RUNNER_TEMP: the normal one is C:\Users\RUNNER~1\... on github
$temp = if ($env:RUNNER_TEMP) { $env:RUNNER_TEMP } else { [IO.Path]::GetTempPath() }
$temp = Join-Path $temp "player-test-$PID"
$root = Join-Path $temp 'Local App Data'
$pkg = Join-Path $temp 'unzipped'
$phoenix = Join-Path $root (Join-Path 'Phencord' 'phoenix')
$app = Join-Path $root (Join-Path 'DiscordDevelopment' 'app-1.0.2')
$config = Join-Path $root (Join-Path 'Phencord' 'config.json')
$bad = 0

function Check($what, $ok) {
    if ($ok) { Write-Host "ok   $what" } else { Write-Host "FAIL $what" -ForegroundColor Red; $script:bad++ }
}
function New-Dll($path, $version, $marker) {
    [IO.File]::WriteAllText($path, "MZ....phencord-build[....phencord-build[$version beta 0ed9f6f]...$marker....")
}
function Run([string[]]$more) {
    # Write-Host of the child ends up in its stdout
    $script:said = (& $Shell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $pkg 'setup.ps1') -Root $root -NoWait @more 2>&1 | Out-String)
    $script:code = $LASTEXITCODE
}
function Reset($version) {
    Remove-Item $temp -Recurse -Force -ErrorAction SilentlyContinue
    New-Item $phoenix, $app, $pkg -ItemType Directory -Force | Out-Null
    Copy-Item (Join-Path $setup '*') $pkg
    New-Dll (Join-Path $pkg 'phencord.dll') '0.3.13' 'hideWhenPaused'
    New-Dll (Join-Path $phoenix 'phencord.dll') $version 'original'
    New-Dll (Join-Path $app 'phencord.dll') $version 'original'
    [IO.File]::WriteAllText($config, $json)
}
function Same($a, $b) { (Get-FileHash $a).Hash -eq (Get-FileHash $b).Hash }

$json = "{`n  `"active_theme`": `"schön.theme.css`",`n  `"plugins`": {`n    `"spotifyPlayer`": true`n  },`n  `"updates`": {`n    `"auto_check`": true,`n    `"github_repo`": `"aerosstube/phencord`",`n    `"channel`": `"beta`"`n  }`n}`n"

Reset '0.3.12'
Run
Check 'another version is refused' ($code -eq 1 -and $said -match 'You have Phencord 0\.3\.12')
Check '  and nothing was changed' ([IO.File]::ReadAllText($config) -ceq $json -and -not (Same "$pkg/phencord.dll" "$phoenix/phencord.dll"))

Reset '0.3.13'
[IO.File]::WriteAllText("$phoenix/phencord.dll.original", 'old')
[IO.File]::WriteAllText("$phoenix/spotifyplayer.txt", '123')
$bin = Join-Path $root (Join-Path 'Phencord' 'bin')
New-Item $bin -ItemType Directory | Out-Null
[IO.File]::WriteAllText("$bin/phencord.dll", 'mine')
[IO.File]::WriteAllText("$bin/phencord.dll.original", 'theirs')
Run
Check 'it installs' ($code -eq 0 -and $said -match 'Done')
Check '  into both discords' ((Same "$pkg/phencord.dll" "$phoenix/phencord.dll") -and (Same "$pkg/phencord.dll" "$app/phencord.dll"))
Check '  and cleans up after itself' (@(Get-ChildItem $phoenix, $app, $bin -File).Count -eq 3 -and [IO.File]::ReadAllText("$bin/phencord.dll") -eq 'theirs')
Check '  and only changes the update source' ([IO.File]::ReadAllText($config) -ceq $json.Replace('aerosstube/phencord', 'ReeZYT/phencord-spotify-player'))
Check '  without a BOM' ([IO.File]::ReadAllBytes($config)[0] -eq 123)
Run
Check 'a second time is fine' ($code -eq 0)

# this one downloads the real phencord
$soloist = Join-Path $root (Join-Path 'Phencord' 'spotify-player')
New-Item (Join-Path $soloist 'data') -ItemType Directory -Force | Out-Null
Run '-Uninstall'
Check 'it uninstalls' ($code -eq 0 -and $said -match 'original Phencord again')
$back = Join-Path $phoenix 'phencord.dll'
Check '  with the original dll' ((Get-Item $back).Length -gt 5MB -and (Same $back "$app/phencord.dll"))
Check '  and without the login of spotify' (-not (Test-Path $soloist))
Check '  and the original update source' ([IO.File]::ReadAllText($config) -ceq $json)
Run '-Uninstall'
Check 'a second time is fine' ($code -eq 0)

Reset '0.3.13'
Remove-Item $config
Run
Check 'no settings yet' ($code -eq 0 -and ([IO.File]::ReadAllText($config) | ConvertFrom-Json).updates.github_repo -eq 'ReeZYT/phencord-spotify-player')
[IO.File]::WriteAllText($config, '{ "updates": { "channel": "beta" } }')
Run
$now = [IO.File]::ReadAllText($config) | ConvertFrom-Json
Check 'settings without an update source' ($now.updates.github_repo -eq 'ReeZYT/phencord-spotify-player' -and $now.updates.channel -eq 'beta')

Reset '0.3.13'
Remove-Item "$pkg/phencord.dll"
Run
Check 'dll missing' ($code -eq 1 -and $said -match 'Unzip everything')
Reset '0.3.13'
Remove-Item "$phoenix/phencord.dll", "$app/phencord.dll"
Run
Check 'no phencord' ($code -eq 1 -and $said -match 'Phencord not found')

if ($env:OS -eq 'Windows_NT') {
    Reset '0.3.13'
    Copy-Item "$env:SystemRoot\System32\ping.exe" "$phoenix\Discord.exe"
    $discord = Start-Process "$phoenix\Discord.exe" '-n 60 127.0.0.1' -PassThru -WindowStyle Hidden
    Start-Sleep 1
    Run
    Check 'discord is open' ($code -eq 1 -and $said -match 'still running' -and -not (Same "$pkg/phencord.dll" "$phoenix/phencord.dll"))
    $discord | Stop-Process -Force
    $discord.WaitForExit()
}

# the made up dlls above only help if the real one looks the same
$built = Join-Path (Split-Path $PSScriptRoot) 'dist/phencord.dll'
if (Test-Path $built) {
    Reset '0.3.13'
    Copy-Item $built "$phoenix/phencord.dll"
    Run
    Check 'knows the version of the real dll' ($said -match 'You have Phencord \d' -or $code -eq 0)
    Run '-Uninstall'
    Check '  and that it has the player' ($code -eq 0 -and $said -match 'Getting the original' -and -not (Same $built "$phoenix/phencord.dll"))
}

Remove-Item $temp -Recurse -Force -ErrorAction SilentlyContinue
if ($bad) { Write-Host "$bad failed"; exit 1 }
exit 0 # otherwise it's the exit code of the last setup.ps1

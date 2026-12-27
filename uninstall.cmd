@echo off
setlocal EnableExtensions
title Remove SpotifyPlayer from Phencord
set /a FOUND=0

tasklist /fi "imagename eq DiscordDevelopment.exe" 2>nul | find /i "DiscordDevelopment.exe" >nul
if not errorlevel 1 (
  echo Discord Phoenix is still running. Quit it completely first, tray icon included.
  goto end
)
call :folder "%LOCALAPPDATA%\Phencord\bin"
call :folder "%LOCALAPPDATA%\Phencord\phoenix"
call :folder "%LOCALAPPDATA%\DiscordPhoenix"
call :folder "%LOCALAPPDATA%\DiscordDevelopment"
for /d %%D in ("%LOCALAPPDATA%\DiscordDevelopment\app-*") do call :folder "%%~D"
echo.
if %FOUND%==0 (echo Nothing to undo.) else (echo Done, the original Phencord is back.)
goto end

:folder
if not exist "%~1\phencord.dll.original" exit /b 0
set /a FOUND+=1
move /y "%~1\phencord.dll.original" "%~1\phencord.dll" >nul
if exist "%~1\phencord.dll.original" (
  echo Failed: "%~1"
  exit /b 0
)
if exist "%~1\spotifyplayer.txt" del "%~1\spotifyplayer.txt"
echo Restored: "%~1"
exit /b 0

:end
echo.
pause

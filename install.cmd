@echo off
setlocal EnableExtensions
title SpotifyPlayer for Phencord
set "NEW=%~dp0phencord.dll"
set "BASE=0.3.12"
set /a FOUND=0
set /a FAILED=0

if not exist "%NEW%" (
  echo phencord.dll is missing. Unzip everything first.
  goto end
)
tasklist /fi "imagename eq DiscordDevelopment.exe" 2>nul | find /i "DiscordDevelopment.exe" >nul
if not errorlevel 1 (
  echo Discord Phoenix is still running. Quit it completely first, tray icon included.
  goto end
)

rem this dll only fits one phencord version
set "VERSION="
for /f "tokens=2,*" %%A in ('reg query "HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Phencord" /v DisplayVersion 2^>nul ^| find "DisplayVersion"') do set "VERSION=%%B"
if not defined VERSION goto swap
if "%VERSION%"=="%BASE%" goto swap
echo You have Phencord %VERSION%, but this build is for %BASE%. Nothing was changed.
goto end

:swap
for %%F in ("%NEW%") do set "NEWSIZE=%%~zF"
call :folder "%LOCALAPPDATA%\Phencord\bin"
call :folder "%LOCALAPPDATA%\Phencord\phoenix"
call :folder "%LOCALAPPDATA%\DiscordPhoenix"
call :folder "%LOCALAPPDATA%\DiscordDevelopment"
for /d %%D in ("%LOCALAPPDATA%\DiscordDevelopment\app-*") do call :folder "%%~D"
echo.
if %FOUND%==0 (
  echo Phencord not found. Get it here first: https://phencord.com/install/
  goto end
)
if not %FAILED%==0 (
  echo Something went wrong. Run uninstall.cmd to get the original back.
  goto end
)
echo Done. Start Discord Phoenix and turn the plugin on:
echo   User Settings - Phencord Settings - Plugins - SpotifyPlayer
goto end

:folder
if not exist "%~1\phencord.dll" exit /b 0
set /a FOUND+=1
rem keep the backup if the dll in there is already ours (the txt has its size)
for %%F in ("%~1\phencord.dll") do set "OLDSIZE=%%~zF"
set "OURS="
if exist "%~1\spotifyplayer.txt" set /p OURS=<"%~1\spotifyplayer.txt"
if "%OLDSIZE%"=="%OURS%" goto copy
rem first two builds, before the txt
if "%OLDSIZE%"=="25633792" goto copy
if "%OLDSIZE%"=="25635840" goto copy
copy /y "%~1\phencord.dll" "%~1\phencord.dll.original" >nul
if errorlevel 1 goto failed
:copy
copy /y "%NEW%" "%~1\phencord.dll" >nul
if errorlevel 1 goto failed
>"%~1\spotifyplayer.txt" echo %NEWSIZE%
echo Installed: "%~1"
exit /b 0
:failed
echo Failed: "%~1"
set /a FAILED+=1
exit /b 0

:end
echo.
pause

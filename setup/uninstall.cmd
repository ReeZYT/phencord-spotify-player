@echo off
title Remove SpotifyPlayer from Phencord
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0setup.ps1" -Uninstall
pause

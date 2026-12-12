@echo off
rem Install aniworld for the current user. Windows blocks .ps1 files by
rem default, so this starts PowerShell with the script policy bypassed.
rem   install.cmd
rem   install.cmd -Prefix D:\Tools
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0install.ps1" %*

@echo off
rem Test A: show the window before the first frame
set SPOTIFAST_DIAG_SHOW_EARLY=1
start "" "%~dp0spotifast.exe"

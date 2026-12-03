@echo off
rem Test C: both A and B
set SPOTIFAST_DIAG_SHOW_EARLY=1
set SPOTIFAST_DIAG_NO_VSYNC=1
start "" "%~dp0spotifast.exe"

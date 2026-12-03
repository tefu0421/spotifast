@echo off
rem Test B: do not wait for the compositor (vsync off)
set SPOTIFAST_DIAG_NO_VSYNC=1
start "" "%~dp0spotifast.exe"

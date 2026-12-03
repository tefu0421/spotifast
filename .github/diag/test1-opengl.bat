@echo off
rem Minimal OpenGL window, the way Spotifast draws (original egui order)
set SPOTIFAST_HIDE_UNTIL_FIRST_FRAME=1
start "" "%~dp0gltest.exe"

@echo off
rem Start the web UI. Arguments are passed through:
rem   aniworld-w --port 9000
rem   aniworld-w --host 0.0.0.0
"%~dp0aniworld.exe" web %*

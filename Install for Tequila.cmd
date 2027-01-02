@echo off
setlocal
echo Protagonist Swap 4.0 - install for Tequila
echo.
set "D=%~1"
if "%D%"=="" set /p "D=Drag your Tequila folder here (the one with tequila.exe and launcher-config.json) and press Enter: "
set "D=%D:"=%"
if "%D:~-1%"=="\" set "D=%D:~0,-1%"
if not exist "%D%\tequila.exe" ( echo No tequila.exe in "%D%". Nothing changed. & pause & exit /b 1 )
if exist "%D%\native\tequila_native.dll" echo Native found: the mod will load in Native and Classic.
tasklist /fi "imagename eq tequila.exe" | find /i "tequila.exe" >nul && ( echo Close Tequila first. Nothing changed. & pause & exit /b 1 )
tasklist /fi "imagename eq tequila-native.exe" | find /i "tequila-native.exe" >nul && ( echo Close Tequila first. Nothing changed. & pause & exit /b 1 )
tasklist /fi "imagename eq tequila-launcher.exe" | find /i "tequila-launcher.exe" >nul && ( echo Close Tequila first, its launcher too. Nothing changed. & pause & exit /b 1 )
set "S=%~dp0protagonist-swap.dll"
if not exist "%S%" ( echo protagonist-swap.dll not found next to this file. Download it from Releases. & pause & exit /b 1 )
if not exist "%D%\mods" mkdir "%D%\mods"
rem Old copies under other names, in the mods folder and in native\mods (Native reads both): turned off.
for %%F in ("%D%\mods\protagonist*.dll" "%D%\mods\pswap*.dll") do if /i not "%%~nxF"=="protagonist-swap.dll" ( ren "%%F" "%%~nxF.old-copy" && echo Turned off an old copy: %%~nxF )
if exist "%D%\native\mods\protagonist-swap.dll" ( ren "%D%\native\mods\protagonist-swap.dll" protagonist-swap.dll.old-copy && echo Turned off an old copy in native\mods: protagonist-swap.dll )
for %%F in ("%D%\native\mods\protagonist*.dll" "%D%\native\mods\pswap*.dll") do if /i not "%%~nxF"=="protagonist-swap.dll" ( ren "%%F" "%%~nxF.old-copy" && echo Turned off an old copy in native\mods: %%~nxF )
rem A winmm.dll beside tequila.exe is turned off only if it is this mod (Tequila loads it early, in both renderers).
if exist "%D%\winmm.dll" find /c "vicki voice hosts" "%D%\winmm.dll" >nul && ( ren "%D%\winmm.dll" winmm.dll.old-copy && echo Turned off an old copy: winmm.dll )
if defined LARP_MODS_DIR echo Note: LARP_MODS_DIR is set to "%LARP_MODS_DIR%". Tequila loads mods from there first: delete any old protagonist-swap*.dll in it.
if "%LARP_NO_MODS%"=="1" echo WARNING: LARP_NO_MODS=1 is set on this PC: Tequila loads no mods while it is. Nothing was changed for it.
if exist "%D%\mods\protagonist-swap.dll" if not exist "%D%\mods\protagonist-swap.dll.before-4.0" ren "%D%\mods\protagonist-swap.dll" protagonist-swap.dll.before-4.0
copy /y "%S%" "%D%\mods\protagonist-swap.dll" >nul || ( echo Copy failed. & pause & exit /b 1 )
if exist "%~dp0voices\*.pack" ( xcopy /e /i /y /q "%~dp0voices" "%D%\mods\voices" >nul && echo Voice packs copied to mods\voices. )
if exist "%~dp0*.pack" ( ( if not exist "%D%\mods\voices" mkdir "%D%\mods\voices" ) & copy /y "%~dp0*.pack" "%D%\mods\voices\" >nul && echo Voice packs next to this file copied to mods\voices. )
if not exist "%D%\mods\voices\*.pack" echo No voice pack found: the mod works without one. Voice packs are optional downloads.
if exist "%D%\mods\all-off.txt" echo WARNING: All mods are turned off in the Tequila launcher (mods\all-off.txt); turn mods on in its Mods panel.
if exist "%D%\native\mods\all-off.txt" echo WARNING: All mods are turned off in the Tequila launcher (native\mods\all-off.txt); turn mods on in its Mods panel.
if exist "%D%\mods\disabled\protagonist-swap.dll" echo WARNING: an older protagonist-swap.dll is in mods\disabled: Tequila lists it as disabled. Remove it in the launcher's Mods panel.
if exist "%D%\mods\load-order.txt" findstr /i /c:"protagonist-swap.dll" "%D%\mods\load-order.txt" >nul || if exist "%D%\mods\load-order.txt" echo Note: mods\load-order.txt does not list protagonist-swap.dll: it loads after the mods listed there.
set "ENG="
if exist "%D%\launcher-config.json" for /f "tokens=2 delims=:," %%E in ('findstr /c:"\"engine\"" "%D%\launcher-config.json"') do if not defined ENG set "ENG=%%E"
if defined ENG set "ENG=%ENG:"=%"
if defined ENG set "ENG=%ENG: =%"
if defined ENG echo Tequila's launcher is set to the %ENG% renderer. For Classic, turn the launcher's Native switch off.
if not defined ENG echo For Classic, turn the Tequila launcher's Native switch off.
echo Done. Start Tequila from its launcher; press Page Up in the game for the menu. Logs: mods\protagonist-swap.log and mods\vicki-voice.log.
if exist "%D%\mods\protagonist-swap.dll.before-4.0" echo Your old DLL is kept as mods\protagonist-swap.dll.before-4.0.
pause

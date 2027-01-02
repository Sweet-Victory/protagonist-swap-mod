@echo off
setlocal
echo Protagonist Swap 4.0 - install for VODKA
echo.
set "D=%~1"
if "%D%"=="" set /p "D=Drag your VODKA folder here (or type its path) and press Enter: "
set "D=%D:"=%"
if not exist "%D%\vodka.exe" ( echo No vodka.exe in "%D%". Nothing changed. & pause & exit /b 1 )
tasklist /fi "imagename eq vodka.exe" | find /i "vodka.exe" >nul && ( echo Close the game first. Nothing changed. & pause & exit /b 1 )
if not exist "%D%\mods" mkdir "%D%\mods"
if exist "%D%\mods\protagonist-swap.dll" if not exist "%D%\mods\protagonist-swap.dll.before-4.0" ren "%D%\mods\protagonist-swap.dll" protagonist-swap.dll.before-4.0
for %%F in ("%D%\mods\protagonist*.dll" "%D%\mods\pswap*.dll") do if /i not "%%~nxF"=="protagonist-swap.dll" ( ren "%%F" "%%~nxF.old-copy" && echo Turned off an old copy: %%~nxF )
if defined LARP_MODS_DIR echo Note: LARP_MODS_DIR is set to "%LARP_MODS_DIR%". The runtime loads mods from there first: delete any old protagonist-swap*.dll in it.
set "S=%~dp0protagonist-swap.dll"
if not exist "%S%" ( echo protagonist-swap.dll not found next to this file. Download it from Releases. & pause & exit /b 1 )
copy /y "%S%" "%D%\mods\protagonist-swap.dll" >nul || ( echo Copy failed. & pause & exit /b 1 )
if exist "%~dp0voices\*.pack" ( xcopy /e /i /y /q "%~dp0voices" "%D%\mods\voices" >nul && echo Voice packs copied to mods\voices. )
if exist "%~dp0*.pack" ( ( if not exist "%D%\mods\voices" mkdir "%D%\mods\voices" ) & copy /y "%~dp0*.pack" "%D%\mods\voices\" >nul && echo Voice packs next to this file copied to mods\voices. )
if not exist "%D%\mods\voices\*.pack" echo No voice pack found: the mod works without one. Voice packs are optional downloads.
echo Done. Start VODKA; press Page Up for the menu, pick who Lucia and Jason play as.
echo Your old DLL is kept as mods\protagonist-swap.dll.before-4.0.
pause

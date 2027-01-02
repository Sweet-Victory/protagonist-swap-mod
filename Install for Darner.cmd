@echo off
setlocal
echo Protagonist Swap 4.0 - install for Darner
echo.
set "D=%~1"
if "%D%"=="" set /p "D=Drag your Darner folder here (the one with darner.exe) and press Enter: "
set "D=%D:"=%"
if not exist "%D%\darner.exe" ( echo No darner.exe in "%D%". Nothing changed. & pause & exit /b 1 )
tasklist /fi "imagename eq darner.exe" | find /i "darner.exe" >nul && ( echo Close the game first. Nothing changed. & pause & exit /b 1 )
if not exist "%D%\mods" mkdir "%D%\mods"
if exist "%D%\mods\protagonist-swap.dll" if not exist "%D%\mods\protagonist-swap.dll.before-4.0" ren "%D%\mods\protagonist-swap.dll" protagonist-swap.dll.before-4.0
for %%F in ("%D%\mods\protagonist*.dll" "%D%\mods\pswap*.dll") do if /i not "%%~nxF"=="protagonist-swap.dll" ( ren "%%F" "%%~nxF.old-copy" && echo Turned off an old copy: %%~nxF )
if exist "%LOCALAPPDATA%\darner\mods\protagonist-swap.dll" echo Note: %LOCALAPPDATA%\darner\mods also holds a protagonist-swap.dll: delete it, keep only one.
if "%DARNER_NO_MODS%"=="1" echo WARNING: DARNER_NO_MODS=1 is set on this PC: Darner loads no mods while it is.
set "S=%~dp0protagonist-swap.dll"
if not exist "%S%" ( echo protagonist-swap.dll not found next to this file. Download it from Releases. & pause & exit /b 1 )
copy /y "%S%" "%D%\mods\protagonist-swap.dll" >nul || ( echo Copy failed. & pause & exit /b 1 )
if exist "%~dp0voices\*.pack" ( xcopy /e /i /y /q "%~dp0voices" "%D%\mods\voices" >nul && echo Voice packs copied to mods\voices. )
if exist "%~dp0*.pack" ( ( if not exist "%D%\mods\voices" mkdir "%D%\mods\voices" ) & copy /y "%~dp0*.pack" "%D%\mods\voices\" >nul && echo Voice packs next to this file copied to mods\voices. )
if not exist "%D%\mods\voices\*.pack" echo No voice pack found: the mod works without one. Voice packs are optional downloads.
echo Done. Start Darner; press Page Up for the menu, pick who Lucia and Jason play as.
echo Your old DLL is kept as mods\protagonist-swap.dll.before-4.0.
pause

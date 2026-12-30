@echo off
setlocal
cd /d "%~dp0"
set "LARP_GAME_DIR=D:\Grand Theft Auto VI"
set "MOONSHINE_PROGRESS=1"
set "LARP_LOG_FILE=%~dp0moonshine.log"
set "LARP_DATA_DIR=D:\Tequila\data"
set "LARP_CACHE_DIR=D:\Tequila\cache"
set "LARP_SHADER_REPLACE=%~dp0shader-replace"
set "LARP_GAME_LANGUAGE=pt-BR"
set "LARP_LAZY_PIPELINES=demand"
set "LARP_DEMAND_LOOKAHEAD=1"
set "LARP_DEFER_LISTS="
set "LARP_WAIT_PIPELINES="
set "LARP_QUAD_PREWARM=0"
set "LARP_DEFERRED_DRAIN=0"
set "LARP_ASYNC_COMPUTE=0"
set "LARP_FRAME_RATE=30"
set "LARP_UPSCALER=off"
set "LARP_TEXTURE_DETAIL=2 levels down"
set "LARP_RESOLUTION=1920x1080"
set "LARP_DSTORAGE_CACHE_GB=4"
set "action=--execute"
if /i "%~1"=="--check" (
 set "action="
 set "LARP_CACHE_DIR=%TEMP%\Moonshine-Check\cache"
 set "LARP_DATA_DIR=%TEMP%\Moonshine-Check\data"
 set "LARP_LOG_FILE=%TEMP%\Moonshine-Check.log"
)
echo Moonshine - demand mode with live pipeline progress
if not exist MoonshineProgress.exe exit /b 2
if defined action if not exist "%LARP_DATA_DIR%\7952987A" goto missing
moonshine-demand.exe run "%LARP_GAME_DIR%\game_scarlett_master.exe" --console series-s %action%
exit /b %errorlevel%
:missing
echo Cannot access your Tequila saves. Check D:\Tequila\data before playing.
pause
exit /b 1

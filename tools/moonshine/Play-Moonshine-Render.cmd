@echo off
setlocal
set "ROOT=%~dp0"
if not exist "%ROOT%moonshine-demand.exe" set "ROOT=D:\MoonshineDemand\MoonshineDemand\"
if not exist "%ROOT%moonshine-demand.exe" goto missing
cd /d "%ROOT%" || exit /b 1
set "LARP_GAME_DIR=D:\Grand Theft Auto VI"
set "MOONSHINE_PROGRESS=1"
set "LARP_LOG_FILE=%ROOT%moonshine-render.log"
set "LARP_DATA_DIR=D:\Tequila\data"
set "LARP_CACHE_DIR=D:\Tequila\cache"
set "LARP_SHADER_REPLACE=%ROOT%shader-replace"
set "LARP_GAME_LANGUAGE=pt-BR"
set "LARP_LAZY_PIPELINES=demand"
set "LARP_DEMAND_LOOKAHEAD=1"
set "LARP_DEFER_LISTS="
set "LARP_WAIT_PIPELINES=1"
set "LARP_QUAD_PREWARM=0"
set "LARP_DEFERRED_DRAIN=0"
set "LARP_ASYNC_COMPUTE=0"
set "LARP_FRAME_RATE=30"
set "LARP_UPSCALER=off"
set "LARP_TEXTURE_DETAIL=2 levels down"
rem RTX 3060 Laptop 6 GB. Keep room below the observed 5226 MB DXGI budget.
rem Reserve space before copy heaps grow during world loading.
set "LARP_COPY_ADMIT_RESERVE_MB=1408"
set "LARP_DRAW_SCALE=60%%"
set "LARP_FULL_REFLECTIONS=off"
set "LARP_RESOLUTION=1280x720"
set "LARP_MOONSHINE_PERCEPTUAL=1"
if /i "%~1"=="--900p" set "LARP_RESOLUTION=1600x900"
if /i "%~1"=="--1080p" set "LARP_RESOLUTION=1920x1080"
if /i "%~1"=="--baseline" set "LARP_MOONSHINE_PERCEPTUAL=0"
if /i "%~1"=="--low-vram" (
 set "LARP_DRAW_SCALE=40%%"
)
echo Moonshine - perceptual detail %LARP_MOONSHINE_PERCEPTUAL%, output %LARP_RESOLUTION%, distance %LARP_DRAW_SCALE%
set "LARP_COPY_SLAB_BUDGET=1"
set "LARP_DSTORAGE_CACHE_GB=4"
set "action=--execute"
if /i "%~1"=="--check" (
 set "action="
 set "LARP_CACHE_DIR=%TEMP%\Moonshine-Check\cache"
 set "LARP_DATA_DIR=%TEMP%\Moonshine-Check\data"
 set "LARP_LOG_FILE=%TEMP%\Moonshine-Check.log"
)
echo Moonshine - demand mode, parallel recording and full pipeline waits
if not exist MoonshineProgress.exe exit /b 2
if defined action if not exist "%LARP_DATA_DIR%\7952987A" goto missing
moonshine-demand.exe run "%LARP_GAME_DIR%\game_scarlett_master.exe" --console series-s --card-budget 4608 --stream-budget 1280 %action%
exit /b %errorlevel%
:missing
echo Check D:\MoonshineDemand\MoonshineDemand and D:\Tequila\data.
pause
exit /b 1

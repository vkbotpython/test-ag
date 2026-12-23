@echo off
setlocal EnableExtensions

cd /d "%~dp0"

set "PROFILE=release"
set "TARGET="
set "CARGO_ARGS="

:parse_args
if "%~1"=="" goto args_done
if /I "%~1"=="release" (
    set "PROFILE=release"
    shift
    goto parse_args
)
if /I "%~1"=="--release" (
    set "PROFILE=release"
    shift
    goto parse_args
)
if /I "%~1"=="debug" (
    set "PROFILE=debug"
    shift
    goto parse_args
)
if /I "%~1"=="--debug" (
    set "PROFILE=debug"
    shift
    goto parse_args
)
if /I "%~1"=="--target" (
    if "%~2"=="" (
        echo [ERROR] Missing value for --target 1>&2
        exit /b 2
    )
    set "TARGET=%~2"
    shift
    shift
    goto parse_args
)
if /I "%~1"=="-h" goto usage
if /I "%~1"=="--help" goto usage
set "CARGO_ARGS=%CARGO_ARGS% %1"
shift
goto parse_args

:usage
echo Usage: build.bat [release^|debug] [--target TRIPLE] [cargo args...]
echo.
echo Examples:
echo   build.bat
echo   build.bat debug
echo   build.bat --target aarch64-pc-windows-msvc
exit /b 0

:args_done
where cargo >nul 2>nul
if errorlevel 1 (
    echo [ERROR] cargo was not found in PATH. Install Rust from https://rustup.rs 1>&2
    exit /b 1
)

if /I "%PROFILE%"=="debug" (
    set "PROFILE_DIR=debug"
) else (
    set "PROFILE_DIR=release"
)

set "ARCH_NAME="
if defined TARGET (
    echo %TARGET% | findstr /I "aarch64 arm64" >nul
    if not errorlevel 1 set "ARCH_NAME=arm64"
    echo %TARGET% | findstr /I "x86_64 amd64" >nul
    if not errorlevel 1 set "ARCH_NAME=x64"
)
if defined ARCH_NAME goto arch_done
set "HOST_ARCH=%PROCESSOR_ARCHITECTURE%"
if defined PROCESSOR_ARCHITEW6432 set "HOST_ARCH=%PROCESSOR_ARCHITEW6432%"
if /I "%HOST_ARCH%"=="AMD64" set "ARCH_NAME=x64"
if /I "%HOST_ARCH%"=="ARM64" set "ARCH_NAME=arm64"
if /I "%HOST_ARCH%"=="x86" set "ARCH_NAME=x86"
:arch_done
if not defined ARCH_NAME set "ARCH_NAME=unknown"

echo [build] profile: %PROFILE_DIR%
if defined TARGET echo [build] target:  %TARGET%

if /I "%PROFILE%"=="release" (
    set "PROFILE_FLAG=--release"
) else (
    set "PROFILE_FLAG="
)

if defined TARGET (
    cargo build %PROFILE_FLAG% --target "%TARGET%" %CARGO_ARGS%
) else (
    cargo build %PROFILE_FLAG% %CARGO_ARGS%
)
if errorlevel 1 (
    echo [ERROR] Build failed. 1>&2
    exit /b 1
)

if defined TARGET (
    set "ARTIFACT=target\%TARGET%\%PROFILE_DIR%\open-ag-patcher.exe"
) else (
    set "ARTIFACT=target\%PROFILE_DIR%\open-ag-patcher.exe"
)

if not exist "%ARTIFACT%" (
    echo [ERROR] Build artifact not found: %ARTIFACT% 1>&2
    exit /b 1
)

if not exist "dist" mkdir "dist"
set "OUTPUT=dist\Open_AG_Patcher_Windows_%ARCH_NAME%.exe"
copy /Y "%ARTIFACT%" "%OUTPUT%" >nul
if errorlevel 1 (
    echo [ERROR] Failed to copy artifact to %OUTPUT% 1>&2
    exit /b 1
)

for %%F in ("%OUTPUT%") do set "OUTPUT_SIZE=%%~zF"
echo [OK] Built: %OUTPUT%
echo [OK] Size:  %OUTPUT_SIZE% bytes
exit /b 0

@ECHO OFF
REM Usage:
REM   build.cmd         Build the workspace
REM   build.cmd clean   Remove build output only

PUSHD "%~dp0..\SourceCode"

IF /I "%~1"=="clean" (
    cargo clean
) ELSE (
    cargo build
)

SET RESULT=%ERRORLEVEL%
POPD
EXIT /B %RESULT%

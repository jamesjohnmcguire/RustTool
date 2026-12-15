@ECHO OFF
:: Usage:
::   build.cmd         Build the workspace
::   build.cmd clean   Remove build output only

PUSHD "%~dp0..\SourceCode"

IF /I "%~1"=="clean" (
	cargo clean
) ELSE (
	cargo build
)

SET exitCode=%ERRORLEVEL%
POPD
EXIT /B %exitCode%

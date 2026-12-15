#!/usr/bin/env bash
# Usage:
#   build.sh         Build the workspace
#   build.sh clean   Remove build output only
#
# Note: In Git Bash on Windows, /usr/bin/link can shadow the MSVC link.exe,
# causing link errors. If so, use build.cmd from cmd or PowerShell instead.

scriptDirectory="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
sourceDirectory="$scriptDirectory/../SourceCode"

cd "$sourceDirectory" || exit 1

if [ "$1" = "clean" ]
then
	cargo clean
else
	cargo build
fi

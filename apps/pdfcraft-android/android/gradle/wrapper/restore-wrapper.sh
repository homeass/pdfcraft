#!/usr/bin/env sh
# Restore gradle-wrapper.jar from the base64 copy kept for text-only transport.
set -eu
dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
cd "$dir"
expected=7d3a4ac4de1c32b59bc6a4eb8ecb8e612ccd0cf1ae1e99f66902da64df296172
base64 -d gradle-wrapper.jar.base64 > gradle-wrapper.jar
actual=$(sha256sum gradle-wrapper.jar | cut -d' ' -f1)
if [ "$actual" != "$expected" ]; then
    echo "gradle-wrapper.jar checksum mismatch: $actual" >&2
    exit 1
fi
echo "gradle-wrapper.jar restored ($actual)"

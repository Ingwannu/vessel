#!/usr/bin/env bash
set -euo pipefail

if [[ $# != 1 || $1 != /* ]]; then
    printf 'Usage: %s /absolute/path/to/vessel-gpui-webview\n' "$0" >&2
    exit 2
fi

source_file="$(dirname -- "$0")/main.c"
output=$1
pkg-config --exists 'gtk+-3.0 >= 3.24' 'webkit2gtk-4.1 >= 2.42'
flags="$(pkg-config --cflags --libs gtk+-3.0 webkit2gtk-4.1)"
read -r -a arguments <<< "$flags"
"${CC:-cc}" -std=c11 -O2 -fstack-protector-strong -D_FORTIFY_SOURCE=2 \
    -Wall -Wextra -Werror "$source_file" -o "$output" "${arguments[@]}"

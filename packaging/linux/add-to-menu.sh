#!/bin/sh
# Adds Statecraft to the applications menu for this user. Run it again after moving the folder.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
menu="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
mkdir -p "$menu"
while IFS= read -r line; do
    case $line in
        Exec=*) printf 'Exec="%s/statecraft"\n' "$here" ;;
        Icon=*) printf 'Icon=%s/statecraft.png\n' "$here" ;;
        *) printf '%s\n' "$line" ;;
    esac
done < "$here/statecraft.desktop" > "$menu/statecraft.desktop"
echo "Added to the menu: $menu/statecraft.desktop"

#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if (( EUID == 0 )); then echo 'Запускайте от обычного пользователя без sudo.' >&2; exit 1; fi
sha256sum -c SHA256SUMS
bin="$HOME/.local/bin"
apps="$HOME/.local/share/applications"
mkdir -p "$bin" "$apps"
tmp=$(mktemp "$bin/.cybermod-XXXXXX")
trap 'rm -f -- "$tmp"' EXIT
install -m 755 cybermod "$tmp"
if [[ -f "$bin/cybermod" ]]; then
    cp -p --remove-destination "$bin/cybermod" "$bin/cybermod.previous"
fi
mv -fT "$tmp" "$bin/cybermod"
cat > "$apps/cybermod.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=CyberMod
Exec="$bin/cybermod"
Icon=applications-games
Categories=Game;Utility;
Terminal=false
DESKTOP
echo "Готово. Запуск из меню или через $bin/cybermod"
if systemctl --user is-enabled --quiet cybermod.service 2>/dev/null; then
    echo 'Обнаружена служба 1.x. Проверьте её и при необходимости отключите командой systemctl --user disable --now cybermod.service'
fi

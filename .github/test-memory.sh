#!/usr/bin/env bash
set -euo pipefail
# テストをまとめた後はリンク先が少ない。空きがある台で SDK の削除を待たない。
if (( $(df -BG --output=avail / | tail -1 | tr -d ' G') < 22 )); then
  sudo rm -rf /usr/local/lib/android /usr/share/dotnet
fi
sudo fallocate -l 12G /swap-build || sudo dd if=/dev/zero of=/swap-build bs=1M count=12288
sudo chmod 600 /swap-build
sudo mkswap /swap-build
sudo swapon /swap-build
free -h
df -h /

#!/bin/sh
set -e
cd "$(dirname "$(realpath "$0")")"
if ! (cd ui && npm ci && npm run build) || ! cargo install --path . --locked --root "$HOME/.local"; then
  echo "Build failed. On Arch, install missing packages with pacman -S --needed spirv-headers cmake vulkan-headers shaderc webkit2gtk-4.1 npm clang." >&2
  exit 1
fi
install -Dm644 assets/flamewake.svg "$HOME/.local/share/icons/hicolor/scalable/apps/flamewake.svg"
install -Dm644 assets/flamewake.desktop "$HOME/.local/share/applications/flamewake.desktop"

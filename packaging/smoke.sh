#!/bin/bash
# Installs what was packaged, starts it and keeps a picture of the screen in seen/. packaging/smoke.sh <folder with the package>
set -euo pipefail
mkdir -p seen "$FLAMEWAKE_HOME"
case "$RUNNER_OS" in
  Linux)
    tar -C "$FLAMEWAKE_HOME" -xzf "$1"/*.tar.gz
    if ldd "$FLAMEWAKE_HOME/bin/flamewake" | grep 'not found'; then exit 1; fi
    Xvfb :7 -screen 0 1280x860x24 & export DISPLAY=:7
    sleep 2
    # A bus of its own: on the one of the build server GTK waits 25 seconds for a portal that never answers.
    dbus-run-session -- "$FLAMEWAKE_HOME/bin/flamewake" > seen/log.txt 2>&1 & ;;
  macOS)
    hdiutil attach -nobrowse -mountpoint "$FLAMEWAKE_HOME/dmg" "$1"/*.dmg
    cp -R "$FLAMEWAKE_HOME/dmg/Flamewake.app" /Applications/
    /Applications/Flamewake.app/Contents/MacOS/flamewake > seen/log.txt 2>&1 & ;;
  Windows)
    MSYS2_ARG_CONV_EXCL='*' "$1"/flamewake-windows-x64.exe /VERYSILENT /SUPPRESSMSGBOXES
    "$(cygpath "$LOCALAPPDATA")/Programs/Flamewake/flamewake.exe" > seen/log.txt 2>&1 & ;;
esac
program=$!
sleep 25
case "$RUNNER_OS" in
  # A page that fell leaves one flat colour.
  Linux) import -window root seen/screen.png; [ "$(identify -format %k seen/screen.png)" -gt 500 ] ;;
  macOS) screencapture -x seen/screen.png || true ;;
  Windows) powershell -Command 'Add-Type -A System.Windows.Forms,System.Drawing; $b=[Windows.Forms.Screen]::PrimaryScreen.Bounds; $i=New-Object Drawing.Bitmap $b.Width,$b.Height; [Drawing.Graphics]::FromImage($i).CopyFromScreen(0,0,0,0,$i.Size); $i.Save("seen\screen.png")' || true ;;
esac
cat seen/log.txt
# Still running after the page asked for its first state.
kill -0 $program
kill $program

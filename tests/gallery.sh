#!/usr/bin/env bash
# Exercise GTK with no connection to the user's desktop or preferences.
set -euo pipefail

cd "$(dirname "$0")/.."
cargo build --locked -p a5os-ui --example gallery
binary=$(realpath "${CARGO_TARGET_DIR:-target}/debug/examples/gallery")
output=$(realpath -m "${1:-dist/gallery}")
mkdir -p "$output"
sandbox=$(mktemp -d)
trap 'rm -rf "$sandbox"' EXIT
for contrast in 0 1; do
    home="$sandbox/$contrast"
    mkdir -m 700 "$home"
    if [[ $contrast == 1 ]]; then
        mkdir -p "$home/config/gtk-4.0"
        printf '[Settings]\ngtk-enable-animations=false\n' > "$home/config/gtk-4.0/settings.ini"
    fi
    env -i HOME="$home" PATH=/usr/bin:/bin LANG=C.UTF-8 XDG_RUNTIME_DIR="$home" \
        XDG_CONFIG_HOME="$home/config" XDG_CACHE_HOME="$home/cache" \
        XDG_DATA_HOME="$home/data" XDG_STATE_HOME="$home/state" \
        GDK_BACKEND=x11 GSK_RENDERER=cairo GTK_A11Y=none GSETTINGS_BACKEND=memory \
        XDG_CURRENT_DESKTOP=A5OS:GNOME ADW_DEBUG_COLOR_SCHEME=prefer-light \
        ADW_DEBUG_HIGH_CONTRAST="$contrast" \
        timeout 40 xvfb-run -a -s '-screen 0 1280x800x24 -nolisten tcp' \
        dbus-run-session -- bash -eu -s -- "$binary" "$output" <<'SESSION'
if [[ $ADW_DEBUG_HIGH_CONTRAST == 0 && -d ../packages/a5os-desktop ]]; then
    # Exercise the checkout's theme even when another A5OS version is installed.
    mkdir -p "$XDG_DATA_HOME/themes"
    ln -s "$PWD/../packages/a5os-desktop/usr/share/themes/A5OS" "$XDG_DATA_HOME/themes/HorizonTest"
    for version in 3 4; do
        NO_AT_BRIDGE=1 GIO_USE_VFS=local /usr/bin/python3 -I tests/window-controls.py "$version" "$2"
    done
fi
"$1" >"$HOME/app.log" 2>&1 &
app=$!
trap 'kill "$app" 2>/dev/null || true; cat "$HOME/app.log"' EXIT
output=$2
window=$(xdotool search --sync --onlyvisible --name '^A5OS Gallery$' | head -1)
xdotool windowfocus "$window"
capture() {
    sleep 0.4
    import -window root -trim +repage "$output/$1.png"
}
click() { xdotool mousemove --window "$window" "$1" "$2" click 1; }
logged() { grep -qx "$1" "$HOME/app.log"; }
if [[ $ADW_DEBUG_HIGH_CONTRAST == 1 ]]; then
    capture contrast
    logged 'High contrast = true'
    logged 'Animations = false'
    xdotool key ctrl+n
    capture reduced
    logged 'Opened note'
    click 34 77
    sleep .3
    logged 'Returned home'
    click 28 28
    capture contrast-dark
    logged 'Dark = true'
else
    capture light
    logged 'High contrast = false'
    logged 'Animations = true'
    # Hover outside the 22 px highlight but inside the native close button.
    xdotool mousemove --window "$window" 882 29
    capture close-hover
    xdotool mousemove 10 10
    xdotool key Return
    sleep .4
    xdotool type 'Horizon'
    capture note
    xdotool key Return
    sleep .3
    xdotool key Return
    capture dialog
    logged 'Opened note'
    logged 'Entry length = 7'
    # Escape cancels. Returning to the Back action should prompt again.
    xdotool key Escape
    capture cancel
    logged 'Response = cancel'
    xdotool key Return
    sleep .5
    xdotool key Tab Return
    capture focus
    logged 'Response = discard'
    logged 'Returned home'
    click 777 27
    capture menu
    xdotool key Down Return
    capture empty
    logged 'Opened empty'
    xdotool key Return
    sleep .5
    click 90 177
    capture palette
    logged 'Palette opened'
    xdotool key Escape
    sleep .3
    sizes=(24 32 44)
    for index in "${!sizes[@]}"; do
        click 844 259
        sleep .4
        xdotool key Home
        for ((i=0; i<index; i++)); do xdotool key Down; done
        xdotool key Return
        xdotool mousemove 10 10
        capture "icons-${sizes[index]}"
        logged "Icon size = ${sizes[index]}"
    done
    click 28 28
    capture dark
    logged 'Dark = true'
    xdotool windowsize --sync "$window" 360 480
    capture narrow
    xdotool mousemove --window "$window" 180 310 click --repeat 6 5
    capture narrow-bottom
fi
# The same error dialog must fit a narrow window and honor high contrast.
xdotool key ctrl+e
capture "error-$ADW_DEBUG_HIGH_CONTRAST"
xdotool key Escape
sleep .4
logged 'Error response = close'
xdotool key ctrl+e
sleep .5
xdotool key Return
sleep .4
[[ $(grep -cx 'Error response = close' "$HOME/app.log") == 2 ]]
# GTK 4.24 on Xvfb also emits this on the first plain GtkPopover. Keep the
# full log visible and reject all other diagnostics from the application.
if grep -E 'WARNING|CRITICAL|ERROR|parser error' "$HOME/app.log" |
    grep -vE 'Gdk-WARNING .*gdk_frame_timings_submitted\(\) called on submitted frame\.$'; then
    exit 1
fi
SESSION
done

# Check rendered window surfaces as well as the style manager's state.
pixel() { convert "$output/$1.png" -format '%[pixel:p{12,128}]' info:; }
[[ $(pixel light) != "$(pixel dark)" ]]
[[ $(pixel light) != "$(pixel contrast)" ]]
# Measure the visible mark and hover surface within the 30 × 32 px target.
close_size() {
    convert "$output/$1.png" -crop 30x32+879+14 +repage -trim -format '%wx%h' info:
}
[[ $(close_size light) =~ ^([5-9]|1[0-2])x([5-9]|1[0-2])$ ]]
[[ $(close_size close-hover) == 22x22 ]]
printf 'Gallery checks passed. Captures in %s\n' "$output"

#!/bin/bash
# go.sh DISPLAYNUM apps
n=$1; mkdir -p /tmp/kt/home$n/.config /tmp/kt/run$n; chmod 700 /tmp/kt/run$n
export DISPLAY=:$n HOME=/tmp/kt/home$n XDG_CONFIG_HOME=/tmp/kt/home$n/.config XDG_RUNTIME_DIR=/tmp/kt/run$n LANG=C.UTF-8
Xvfb :$n -screen 0 1280x900x24 >/dev/null 2>&1 & X=$!
sleep 1
dbus-run-session -- bash -c "openbox >/dev/null 2>&1 & ibus-daemon -x -r -p disable >/dev/null 2>&1 & sleep 3; ibus engine vilex; ibus engine; python3 /tmp/kt/lin.py :$n $2" 2>&1 | grep --line-buffered -E '\||ERR|SHOT|class'
kill $X

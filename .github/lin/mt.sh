#!/bin/bash
# mt.sh DISPLAY apps
cd /tmp/kt; rm -rf home$1/.config/vilex; NV="$2" REP=${3:-3} timeout 580 bash go.sh $1 mt > log.$1 2>&1

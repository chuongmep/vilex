cd "$(dirname "$0")"; sudo mkdir -p /tmp/kt; sudo chown $USER /tmp/kt; cp -r lin.py apps.py server.py go.sh web /tmp/kt/
sudo apt-get update -qq; sudo apt-get install -y -qq --no-install-recommends ibus ibus-gtk3 dbus-x11 openbox xdotool xclip xvfb imagemagick fonts-noto-core >/dev/null 2>&1
curl -sLO https://github.com/chuongmep/vilex/releases/download/v0.1.0-beta.9/vilex-linux-x64.deb; sudo apt-get install -y -qq ./vilex-linux-x64.deb >/dev/null 2>&1
google-chrome --version; firefox --version; python3 /tmp/kt/server.py 21 & sleep 1; bash /tmp/kt/go.sh 21 $1
base64 -w0 <(convert "/tmp/kt/$(ls /tmp/kt | grep end.png | head -1)" -resize 60% jpg:-) | sed 's/^/SHOT end /'

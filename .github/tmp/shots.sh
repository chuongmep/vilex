id=io.github.chuongmep.vilex; db="/Library/Application Support/com.apple.TCC/TCC.db"; conf="$HOME/Library/Application Support/vilex"
mkdir -p "$conf" out; T="sudo ./typer"; defaults write -g NSAutomaticSpellingCorrectionEnabled -bool false; defaults write com.apple.TextEdit NSFixedPitchFontSize 26; defaults write com.apple.TextEdit NSFixedPitchFont Helvetica; defaults write com.apple.TextEdit WidthInChars 50; defaults write com.apple.TextEdit HeightInChars 10; defaults write com.apple.TextEdit CheckSpellingWhileTyping -bool false
install() { pkill -9 -x vilex; sleep 1; rm -rf /Applications/Vilex.app; cp -R $1 /Applications/Vilex.app; (/Applications/Vilex.app/Contents/MacOS/vilex --an &) ; sleep 3; pkill -9 -x vilex
  sudo sqlite3 "$db" "INSERT OR REPLACE INTO access (service,client,client_type,auth_value,auth_reason,auth_version,flags,indirect_object_identifier) VALUES('kTCCServiceAccessibility','$id',0,2,4,1,0,'UNUSED');"; sudo pkill -9 -x tccd; sleep 2; start; }
start() { open /Applications/Vilex.app --args --an; sleep 4; }
item='menu bar item 1 of menu bar 1 of (first process whose bundle identifier is "io.github.chuongmep.vilex")'
names() { osascript -e "tell application \"System Events\" to get {title of $item, name of menu items of menu 1 of $item}" 2>&1; }
menu() { osascript -e "tell application \"System Events\" to click $item" >/dev/null 2>&1 & sleep 2; screencapture -x out/$1.png; }
pick() { osascript -e "tell application \"System Events\" to click (first menu item of menu 1 of $item whose name begins with \"$1\")" 2>&1; sleep 1; }
printf "bat=1\nkieu-go=mix\n" > "$conf/cai-dat.txt"
echo "SPOTLIGHT before cos"; sw_vers -productVersion
for b in before after; do install /tmp/$b.app
  for w in cos caf tooi "ban cos caf" "vieetj nam"; do $T spotlight; $T keys "$w" 400; sleep 1; echo "$b $w: $($T text)"; screencapture -x "out/spotlight-$b-${w// /-}.png"; $T keys '!!!' 200; done
  $T spotlight; $T keys "ban<cos" 400; sleep 1; echo "$b ban<cos in the middle: $($T text)"; $T keys '!!!' 200
  $T spotlight; $T keys "cos caf" 60; sleep 1; echo "$b cos caf fast: $($T text)"; $T keys '!!!' 200
done
echo x > /tmp/t.txt; open -a TextEdit /tmp/t.txt; sleep 4; $T keys "ban <<cos" 200; sleep 1; echo "TextEdit after Spotlight, middle: $($T text)"

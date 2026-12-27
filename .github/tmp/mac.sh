cd "$(dirname "$0")"; id=io.github.chuongmep.vilex; db="/Library/Application Support/com.apple.TCC/TCC.db"; conf="$HOME/Library/Application Support/vilex"
sw_vers -productVersion; swiftc -O typer.swift -o typer 2>/dev/null &
(HOMEBREW_NO_AUTO_UPDATE=1 brew install --cask $CASKS 2>&1 | tail -3; echo "brew done $(date +%T)") &
(cd ../../desktop && ./macos/package-app.sh >/dev/null 2>&1 && cp -R target/Vilex.app /Applications/); wait
sudo xattr -rd com.apple.quarantine /Applications/*.app 2>/dev/null; mkdir -p "$conf"; printf "bat=1\nkieu-go=${METHOD:-mix}\n" > "$conf/cai-dat.txt"; touch "$conf/chan-doan.txt"
defaults write -g NSAutomaticSpellingCorrectionEnabled -bool false; defaults write -g NSAutomaticCapitalizationEnabled -bool false; defaults write -g NSAutomaticInlinePredictionEnabled -bool false; defaults write com.apple.Safari WebAutomaticSpellingCorrectionEnabled -bool false; defaults write com.apple.TextEdit CheckSpellingWhileTyping -bool false
V=/Applications/Vilex.app/Contents/MacOS/vilex; $V --phien-ban; $V --vim; ls ~/.vim/plugin; ($V --an &) ; sleep 3; pkill -9 -x vilex
sudo sqlite3 "$db" "INSERT OR REPLACE INTO access (service,client,client_type,auth_value,auth_reason,auth_version,flags,indirect_object_identifier) VALUES('kTCCServiceAccessibility','$id',0,2,4,1,0,'UNUSED');"; sudo pkill -9 -x tccd; sleep 2; open /Applications/Vilex.app --args --an; sleep 4
VILEX=$V python3 -u kt.py $APPS; echo "vilex running: $(pgrep -x vilex)"; cut -d' ' -f4- "$conf/chan-doan.txt" | sort | uniq -c | sort -rn | head -12

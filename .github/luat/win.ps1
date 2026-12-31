Set-Location $PSScriptRoot; reg add "HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\wsl.exe" /v Debugger /t REG_SZ /d systray.exe /f | Out-Null
reg add HKLM\SOFTWARE\Policies\Microsoft\Windows\OOBE /v DisablePrivacyExperience /t REG_DWORD /d 1 /f | Out-Null; reg add HKLM\SOFTWARE\Policies\Microsoft\Edge /v HideFirstRunExperience /t REG_DWORD /d 1 /f | Out-Null
$v="$env:RUNNER_TEMP\vilex.exe"; if ($env:VER -eq "tsf") { mkdir C:\vilex-tsf | Out-Null; Copy-Item "$env:DL\*" C:\vilex-tsf; $v="C:\vilex-tsf\vilex-tsf-setup.exe"; $r=Start-Process regsvr32 "/s C:\vilex-tsf\vilex_tsf.dll" -Wait -PassThru; "regsvr32: $($r.ExitCode)"; if ($env:LOG) { New-Item "$env:TEMP\vilex-tsf.log" -Force | Out-Null } } elseif ($env:VER -eq "main") { Copy-Item "$env:DL\vilex.exe" $v } else { Invoke-WebRequest "https://github.com/chuongmep/vilex/releases/download/v0.1.0-$($env:VER)/vilex-windows-x64.exe" -OutFile $v }
& $v --phien-ban | Out-String; python -m pip install -q playwright pillow pyperclip
if ($env:APP -eq "firefox") { python -m playwright install firefox | Select-Object -Last 1 }
if ($env:APP -eq "vscode") { choco install -y vscode --no-progress | Select-Object -Last 2; $env:CODE="C:\Program Files\Microsoft VS Code\Code.exe" }
if ($env:APP -eq "notepad++") { choco install -y notepadplusplus --no-progress | Select-Object -Last 2 }
if ($env:APP -eq "obsidian") { $r=Invoke-RestMethod https://api.github.com/repos/obsidianmd/obsidian-releases/releases/latest; $a=$r.assets | ? { $_.name -match '^Obsidian-[\d.]+\.exe$' } | Select-Object -First 1; Invoke-WebRequest $a.browser_download_url -OutFile o.exe; Start-Process .\o.exe -ArgumentList '/S' -Wait; $o=Get-ChildItem "$env:LOCALAPPDATA\Programs\Obsidian\Obsidian.exe","$env:LOCALAPPDATA\Obsidian\Obsidian.exe","C:\Program Files\Obsidian\Obsidian.exe" -ErrorAction SilentlyContinue | Select-Object -First 1; $env:OBSIDIAN=$o.FullName; "obsidian: $($env:OBSIDIAN)" }
(New-Object -ComObject Shell.Application).MinimizeAll(); $env:VILEX=$v; $env:PYTHONIOENCODING='utf-8'; [Console]::OutputEncoding=[Text.Encoding]::UTF8
if ($env:APP -eq "word") { & .\office.ps1 }
if ($env:APP -eq "wt") { choco install -y microsoft-windows-terminal --no-progress | Select-Object -Last 1 }
if ($env:PROBE) { python -m pip install -q uiautomation; python -u $env:PROBE; exit }
if ($env:PKG) { $p=$env:PKG.Split('_'); $env:KINDS=$p[0]; $env:ONLY=Get-Content "only-$($p[0]).txt"; if ($p.Length -gt 1) { $env:GAP=$p[1] } }
python -u run.py $env:APP $env:PART $env:OF $env:SECS

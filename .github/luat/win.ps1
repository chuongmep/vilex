Set-Location $PSScriptRoot; reg add "HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\wsl.exe" /v Debugger /t REG_SZ /d systray.exe /f | Out-Null
reg add HKLM\SOFTWARE\Policies\Microsoft\Windows\OOBE /v DisablePrivacyExperience /t REG_DWORD /d 1 /f | Out-Null; reg add HKLM\SOFTWARE\Policies\Microsoft\Edge /v HideFirstRunExperience /t REG_DWORD /d 1 /f | Out-Null
$v="$env:RUNNER_TEMP\vilex.exe"; Copy-Item "$env:DL\vilex.exe" $v; if ($env:VER -eq "both") { $r=Start-Process $v "--them-vscode" -Wait -PassThru; "them: $($r.ExitCode)"; Get-ChildItem "C:\Program Files\Vilex" -Recurse | ForEach-Object { "$($_.FullName) $($_.Length)" } }
& $v --phien-ban | Out-String; python -m pip install -q playwright pillow pyperclip
if ($env:APP -eq "firefox") { python -m playwright install firefox | Select-Object -Last 1 }
if ($env:APP -eq "vscode") { choco install -y vscode --no-progress | Select-Object -Last 2; $env:CODE="C:\Program Files\Microsoft VS Code\Code.exe" }
if ($env:APP -eq "notepad++") { choco install -y notepadplusplus --no-progress | Select-Object -Last 2 }
if ($env:APP -eq "obsidian") { $r=Invoke-RestMethod https://api.github.com/repos/obsidianmd/obsidian-releases/releases/latest; $a=$r.assets | ? { $_.name -match '^Obsidian-[\d.]+\.exe$' } | Select-Object -First 1; Invoke-WebRequest $a.browser_download_url -OutFile o.exe; Start-Process .\o.exe -ArgumentList '/S' -Wait; $o=Get-ChildItem "$env:LOCALAPPDATA\Programs\Obsidian\Obsidian.exe","$env:LOCALAPPDATA\Obsidian\Obsidian.exe","C:\Program Files\Obsidian\Obsidian.exe" -ErrorAction SilentlyContinue | Select-Object -First 1; $env:OBSIDIAN=$o.FullName; "obsidian: $($env:OBSIDIAN)" }
(New-Object -ComObject Shell.Application).MinimizeAll(); $env:VILEX=$v; $env:PYTHONIOENCODING='utf-8'; [Console]::OutputEncoding=[Text.Encoding]::UTF8
if ($env:APP -eq "word") { & .\office.ps1 }
if ($env:APP -eq "wt") { choco install -y microsoft-windows-terminal --no-progress | Select-Object -Last 1 }
if ($env:PROBE) { python -m pip install -q uiautomation; python -u $env:PROBE x 0 1; $env:SKIP=1 }
if ($env:PKG) { $p=$env:PKG.Split('_'); $env:KINDS=$p[0]; $env:ONLY=Get-Content "only-$($p[0]).txt"; if ($p.Length -gt 1) { $env:GAP=$p[1] } }
$env:CASES='moi132.json'; python -u run.py $env:APP 0 1 900; if ($env:APP -in 'chrome','firefox') { $env:KINDS='react'; $env:GAP='80'; python -u run.py $env:APP 0 4 600; $env:KINDS=''; $env:GAP='' }; $env:CASES=''; if (-not $env:SKIP) { python -u run.py $env:APP $env:PART $env:OF $env:SECS }
if ($env:VER -eq "both") { $r=Start-Process $v "--go-vscode" -Wait -PassThru; "go: $($r.ExitCode)"; Test-Path "HKLM:\Software\Classes\CLSID\{6F0F5A3E-2C0B-4B0E-9B61-7A1D5F0C8E21}"; Get-ChildItem "C:\Program Files\Vilex" -Recurse | ForEach-Object { $_.FullName } }

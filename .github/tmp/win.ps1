Set-Location $PSScriptRoot; Get-CimInstance Win32_Process | Where-Object { $_.Name -match '^wsl' } | ForEach-Object { $q=Get-CimInstance Win32_Process -Filter "ProcessId=$($_.ParentProcessId)"; "WSLPARENT $($_.CommandLine) <- $($q.Name) $($q.CommandLine)" }; reg add "HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\wsl.exe" /v Debugger /t REG_SZ /d systray.exe /f | Out-Null; Get-Process WindowsTerminal,wsl,wslinstaller -ErrorAction SilentlyContinue | Where-Object { $_.Name -ne 'WindowsTerminal' -or $_.MainWindowTitle -match 'wsl' } | Stop-Process -Force; $v="$env:RUNNER_TEMP\vilex.exe"
Copy-Item ../../built/vilex.exe $v
python -m pip install -q pyperclip pillow
if ($env:CHOCO) { choco install -y --no-progress $env:CHOCO.Split(' ') | Select-Object -Last 3 }
mkdir "$env:APPDATA\vilex" -Force | Out-Null; [IO.File]::WriteAllText("$env:APPDATA\vilex\cai-dat.txt", "bat=1`nkieu-go=" + $(if ($env:METHOD) { $env:METHOD } else { "mix" }) + "`n")
(Get-CimInstance Win32_OperatingSystem).Caption; reg add HKLM\SOFTWARE\Policies\Microsoft\Windows\OOBE /v DisablePrivacyExperience /t REG_DWORD /d 1 /f | Out-Null; Get-Process | Where-Object { $_.MainWindowTitle } | Select-Object Name,MainWindowTitle | Format-Table | Out-String; Get-Process | Where-Object { $_.Name -match 'OOBE|WWAHost|CloudExperience' } | ForEach-Object { "kill " + $_.Name; Stop-Process $_ -Force }; Start-Sleep 3
(New-Object -ComObject Shell.Application).MinimizeAll()
if ($env:EXE -ne 'base') { Start-Process $v --vim -Wait }; Get-ChildItem "$HOME\vimfiles\plugin","$HOME\.vim\plugin" | Select-Object FullName; Start-Process $v --an; Start-Sleep 4; $env:VILEX=$v; $env:PYTHONIOENCODING='utf-8'; [Console]::OutputEncoding=[Text.Encoding]::UTF8
if ($env:PRE) { & "./$env:PRE" }
python -u kt.py $env:APPS
"vilex running: " + (Get-Process vilex -ErrorAction SilentlyContinue).Count

if (Test-Path "$env:TEMP\page.txt") { Get-Content "$env:TEMP\page.txt" -Encoding utf8 | ForEach-Object { "PAGE " + $_ } }

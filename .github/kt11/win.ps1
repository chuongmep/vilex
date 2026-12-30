Set-Location $PSScriptRoot; Get-CimInstance Win32_Process | Where-Object { $_.Name -match '^wsl' } | ForEach-Object { $q=Get-CimInstance Win32_Process -Filter "ProcessId=$($_.ParentProcessId)"; "WSLPARENT $($_.CommandLine) <- $($q.Name) $($q.CommandLine)" }; reg add "HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\wsl.exe" /v Debugger /t REG_SZ /d systray.exe /f | Out-Null; Get-Process WindowsTerminal,wsl,wslinstaller -ErrorAction SilentlyContinue | Where-Object { $_.Name -ne 'WindowsTerminal' -or $_.MainWindowTitle -match 'wsl' } | Stop-Process -Force; ; $v="$env:RUNNER_TEMP\vilex.exe"
Copy-Item "$env:DL\vilex-windows-x64.exe" $v; & $v --phien-ban | Out-String
python -m pip install -q pyperclip pillow
if ($env:CHOCO) { choco install -y --no-progress $env:CHOCO.Split(' ') | Select-Object -Last 3 }
mkdir "$env:APPDATA\vilex" -Force | Out-Null; [IO.File]::WriteAllText("$env:APPDATA\vilex\cai-dat.txt", "bat=1`nkieu-go=mix`n")
(Get-CimInstance Win32_OperatingSystem).Caption; reg add HKLM\SOFTWARE\Policies\Microsoft\Windows\OOBE /v DisablePrivacyExperience /t REG_DWORD /d 1 /f | Out-Null; foreach ($k in "HideFirstRunExperience") { reg add HKLM\SOFTWARE\Policies\Microsoft\Edge /v $k /t REG_DWORD /d 1 /f | Out-Null }; if ($env:RUNNER_ARCH -eq "ARM64") { Start-Sleep 60 }; Get-Process wsl,wslinstaller -ErrorAction SilentlyContinue | Stop-Process -Force; (New-Object -ComObject Shell.Application).MinimizeAll()
Start-Process $v --vim -Wait; Start-Process $v --an; Start-Sleep 4; $env:VILEX=$v; $env:PYTHONIOENCODING='utf-8'; [Console]::OutputEncoding=[Text.Encoding]::UTF8
python -u kt.py $env:APPS
"vilex running: " + (Get-Process vilex -ErrorAction SilentlyContinue).Count

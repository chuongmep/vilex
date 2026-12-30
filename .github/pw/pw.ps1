Set-Location $PSScriptRoot; reg add "HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\wsl.exe" /v Debugger /t REG_SZ /d systray.exe /f | Out-Null
$v="$env:RUNNER_TEMP\vilex.exe"; Copy-Item "$env:DL\vilex-windows-x64.exe" $v; & $v --phien-ban | Out-String
python -m pip install -q playwright pillow; if ($env:BROWSER -eq "firefox") { python -m playwright install firefox | Select-Object -Last 1 }
reg add HKLM\SOFTWARE\Policies\Microsoft\Windows\OOBE /v DisablePrivacyExperience /t REG_DWORD /d 1 /f | Out-Null; reg add HKLM\SOFTWARE\Policies\Microsoft\Edge /v HideFirstRunExperience /t REG_DWORD /d 1 /f | Out-Null
(New-Object -ComObject Shell.Application).MinimizeAll(); $env:VILEX=$v; $env:PYTHONIOENCODING='utf-8'; [Console]::OutputEncoding=[Text.Encoding]::UTF8
python -u pw.py $env:BROWSER $env:PART 4
"vilex running: " + (Get-Process vilex -ErrorAction SilentlyContinue).Count

# A real Remote Desktop session on this computer: a Python client types, a RichEdit box and Word inside write down what they got
Set-Location $PSScriptRoot; $env:PYTHONIOENCODING='utf-8'; [Console]::OutputEncoding=[Text.Encoding]::UTF8
$pw='Kx9341zzQwe'; net user thu $pw /add ; net localgroup Administrators thu /add | Out-Null; net localgroup "Remote Desktop Users" thu /add | Out-Null
Set-ItemProperty 'HKLM:\System\CurrentControlSet\Control\Terminal Server' fDenyTSConnections 0; Set-ItemProperty 'HKLM:\System\CurrentControlSet\Control\Terminal Server\WinStations\RDP-Tcp' UserAuthentication 0
Set-ItemProperty 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\OOBE' DisablePrivacyExperience 1 -ErrorAction SilentlyContinue; reg add HKLM\SOFTWARE\Policies\Microsoft\Windows\OOBE /v DisablePrivacyExperience /t REG_DWORD /d 1 /f | Out-Null
reg add HKLM\SOFTWARE\Microsoft\ServerManager /v DoNotOpenServerManagerAtLogon /t REG_DWORD /d 1 /f | Out-Null
Start-Service TermService
mkdir C:\t -Force | Out-Null; icacls C:\t /grant "Everyone:(OI)(CI)F" | Out-Null; Copy-Item ../../built/vilex.exe C:\t\; if ($env:INJ -eq 'old') { Invoke-WebRequest https://github.com/chuongmep/vilex/releases/download/v0.1.0-beta.9/vilex-windows-x64.exe -OutFile C:\t\vilex.exe }; Copy-Item sess.ps1,hook.py C:\t\
if ($env:PRE) { & "./$env:PRE" }
$py=(Get-Command python).Source
"@echo off`r`nset PY=$py`r`npowershell -NoProfile -ExecutionPolicy Bypass -File C:\t\sess.ps1 > C:\t\sess.log 2>&1" | Set-Content C:\t\run.cmd -Encoding ascii
reg add HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Run /v thu /d "cmd /c start /min C:\t\run.cmd" /f | Out-Null
python -m pip install -q aardwolf pillow 2>&1 | Select-Object -Last 2
$env:PW=$pw; python -u rdpwin.py; "--- sess.log"; Get-Content C:\t\sess.log -Encoding utf8 | Select-Object -Last 15; "--- hook"; Get-Content C:\t\hook.txt -ErrorAction SilentlyContinue | Select-Object -First 30; qwinsta

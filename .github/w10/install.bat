reg add HKCU\Software\Microsoft\Windows\CurrentVersion\Run /v kt /d "powershell -NoProfile -ExecutionPolicy Bypass -WindowStyle Minimized -File C:\OEM\win10.ps1" /f
start "" powershell -NoProfile -ExecutionPolicy Bypass -WindowStyle Minimized -File C:\OEM\win10.ps1

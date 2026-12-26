Set-Location $PSScriptRoot; $v="$env:RUNNER_TEMP\vilex.exe"
Copy-Item "$env:DL\vilex-windows-x64.exe" $v; & $v --phien-ban | Out-String
python -m pip install -q pyperclip pillow
if ($env:CHOCO) { choco install -y --no-progress $env:CHOCO.Split(' ') | Select-Object -Last 3 }
mkdir "$env:APPDATA\vilex" -Force | Out-Null; [IO.File]::WriteAllText("$env:APPDATA\vilex\cai-dat.txt", "bat=1`nkieu-go=mix`n")
mkdir "$HOME\.vim\plugin" -Force | Out-Null; [IO.File]::WriteAllText("$HOME\.vim\plugin\vilex.vim", ([IO.File]::ReadAllText("$PSScriptRoot\..\..\desktop\src\app\vilex.vim")).Replace('@FILE@', ("$env:APPDATA\vilex\vim.txt").Replace('\','/')))
(Get-CimInstance Win32_OperatingSystem).Caption; (New-Object -ComObject Shell.Application).MinimizeAll()
Start-Process $v --an; Start-Sleep 4; $env:VILEX=$v; $env:PYTHONIOENCODING='utf-8'; [Console]::OutputEncoding=[Text.Encoding]::UTF8
python -u kt.py $env:APPS
"vilex running: " + (Get-Process vilex -ErrorAction SilentlyContinue).Count

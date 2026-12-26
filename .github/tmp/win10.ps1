$ErrorActionPreference='Continue'; $o='\\host.lan\Data\out.txt'; Set-Location C:\OEM
Start-Transcript C:\OEM\log.txt; [Net.ServicePointManager]::SecurityProtocol='Tls12'
(Get-CimInstance Win32_OperatingSystem | ForEach-Object { $_.Caption + ' ' + $_.Version }) | Out-File $o -Encoding utf8
$ProgressPreference='SilentlyContinue'
Invoke-WebRequest https://www.python.org/ftp/python/3.12.8/python-3.12.8-amd64.exe -OutFile py.exe -UseBasicParsing; Start-Process .\py.exe -ArgumentList '/quiet InstallAllUsers=1 PrependPath=1' -Wait
$py='C:\Program Files\Python312\python.exe'; & $py -m pip install -q pyperclip pillow
Invoke-WebRequest https://dl.google.com/chrome/install/latest/chrome_installer.exe -OutFile ch.exe -UseBasicParsing; Start-Process .\ch.exe -ArgumentList '/silent /install' -Wait
foreach ($m in 'mix','vni') { $env:METHOD=$m; mkdir "$env:APPDATA\vilex" -Force | Out-Null; [IO.File]::WriteAllText("$env:APPDATA\vilex\cai-dat.txt","bat=1`nkieu-go=$m`n")
  Get-Process vilex -ErrorAction SilentlyContinue | Stop-Process -Force; Start-Sleep 1; Start-Process C:\OEM\vilex.exe --an; Start-Sleep 4
  $env:VILEX='C:\OEM\vilex.exe'; $env:PYTHONIOENCODING='utf-8'; $env:EXE='new'
  "== $m" | Out-File $o -Append -Encoding utf8
  foreach ($a in 'notepad','winforms','richedit','wpf','conhost','suggest','run_box','edge','chrome') { cmd /c "`"$py`" -u kt.py $a >> $o 2>&1" } }
'DONE' | Out-File $o -Append -Encoding utf8

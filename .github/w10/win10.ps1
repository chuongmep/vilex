$m=New-Object Threading.Mutex($false,"Global\kt"); if (!$m.WaitOne(0)) { exit }
$ErrorActionPreference='Continue'; $o='\\host.lan\Data\out.txt'; Set-Location C:\OEM; [Net.ServicePointManager]::SecurityProtocol='Tls12'; $ProgressPreference='SilentlyContinue'
(Get-CimInstance Win32_OperatingSystem | ForEach-Object { "START " + $_.Caption + ' ' + $_.Version + ' ' + (Get-Date) }) | Out-File $o -Append -Encoding utf8
powercfg /change monitor-timeout-ac 0; powercfg /change standby-timeout-ac 0
$py='C:\Program Files\Python312\python.exe'
if (!(Test-Path $py)) { Invoke-WebRequest https://www.python.org/ftp/python/3.12.8/python-3.12.8-amd64.exe -OutFile py.exe -UseBasicParsing; Start-Process .\py.exe -ArgumentList '/quiet InstallAllUsers=1 PrependPath=1' -Wait }
& $py -m pip install -q pyperclip pillow
mkdir "$env:APPDATA\vilex" -Force | Out-Null; [IO.File]::WriteAllText("$env:APPDATA\vilex\cai-dat.txt","bat=1`nkieu-go=mix`n")
Start-Sleep 150; $env:VILEX='C:\OEM\vilex.exe'; $env:PYTHONIOENCODING='utf-8'
foreach ($a in 'winforms','wpf','conhost','run_box','bamrich','bamnative','goi','tep','edge') { if (Test-Path "done-$a") { continue }
  if (!(Get-Process vilex -ErrorAction SilentlyContinue)) { Start-Process C:\OEM\vilex.exe --an; Start-Sleep 4 }
  $p=Start-Process cmd -ArgumentList "/c `"`"$py`" -u kt.py $a > C:\OEM\$a.txt 2>&1`"" -PassThru -WindowStyle Minimized; if (!$p.WaitForExit(420000)) { "TIMEOUT $a" | Out-File $o -Append -Encoding utf8; taskkill /t /f /pid $p.Id }; "x" > "done-$a"; Get-Content "C:\OEM\$a.txt" -Encoding utf8 | Out-File $o -Append -Encoding utf8 }
"vilex running: $((Get-Process vilex -ErrorAction SilentlyContinue | Measure-Object).Count)" | Out-File $o -Append -Encoding utf8
'DONE' | Out-File $o -Append -Encoding utf8

# Install or update Vilex on Windows 10 and 11, from cmd or PowerShell:
#   curl.exe -fsSL https://raw.githubusercontent.com/chuongmep/vilex/main/cai.ps1 | powershell -NoProfile -Command -
# Messages have no Vietnamese marks, because old consoles cannot show them.
& {
  $ErrorActionPreference = 'Stop'
  $repo = 'chuongmep/vilex'
  $base = if ($env:VILEX_NGUON) { $env:VILEX_NGUON } else { "https://github.com/$repo/releases/latest/download" }
  $file = 'vilex-windows-x64.exe'
  $dir = Join-Path $env:LOCALAPPDATA 'Programs\Vilex'
  $exe = Join-Path $dir 'vilex.exe'
  $new = Join-Path $dir 'vilex.new'
  $sums = Join-Path $dir 'SHA256SUMS.txt'
  New-Item -ItemType Directory -Force $dir | Out-Null
  Write-Host 'Dang tai Vilex...'
  foreach ($x in @(@($file, $new), @('SHA256SUMS.txt', $sums))) {
    curl.exe -fsSL "$base/$($x[0])" -o $x[1]
    if ($LASTEXITCODE -ne 0) { throw "Khong tai duoc $($x[0]) tu $base" }
  }
  $line = Get-Content $sums | Where-Object { $_ -match "\s$([regex]::Escape($file))$" }
  Remove-Item $sums
  if (-not $line -or ($line -split '\s+')[0] -ne (Get-FileHash $new -Algorithm SHA256).Hash) { Remove-Item $new; throw 'Tep tai ve khong khop ma kiem tra, khong cai.' }
  Get-Process vilex -ErrorAction SilentlyContinue | Where-Object { $_.Path -in $exe, $env:VILEX_DANG_CHAY } | Stop-Process -Force
  Start-Sleep -Milliseconds 500
  Move-Item -Force $new $exe
  $link = (New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Vilex.lnk'))
  $link.TargetPath = $exe
  $link.Save()
  Start-Process $exe
  Write-Host 'Da cai. Vilex dang chay o khay, canh dong ho.'
}


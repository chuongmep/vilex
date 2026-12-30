if ($env:USERNAME -ne 'thu') { exit }
$d="$env:APPDATA\vilex"; mkdir $d -Force | Out-Null; [IO.File]::WriteAllText("$d\cai-dat.txt","bat=1`nkieu-go=mix`n")
Start-Process C:\t\vilex.exe --an; Start-Process $env:PY 'C:\t\hook.py' -WindowStyle Hidden; Start-Sleep 5
$utf=New-Object Text.UTF8Encoding $false
if (Test-Path "$env:ProgramFiles\Microsoft Office\root\Office16\WINWORD.EXE") {
  $w=New-Object -ComObject Word.Application; $w.Visible=$true; $doc=$w.Documents.Add(); $w.Activate(); $w.WindowState=1; "word $($w.Version)"
  while ($true) { try { [IO.File]::WriteAllText('C:\t\text.txt',$doc.Content.Text,$utf) } catch { "$_" }; Start-Sleep -Milliseconds 300 }
} else {
  Add-Type -AssemblyName System.Windows.Forms; $f=New-Object Windows.Forms.Form; $f.WindowState='Maximized'; $f.TopMost=$true; $t=New-Object Windows.Forms.RichTextBox; $t.Dock='Fill'; $f.Controls.Add($t)
  $f.Add_Shown({$f.Activate();$t.Focus();[IO.File]::WriteAllText('C:\t\text.txt','',$utf)}); $t.Add_TextChanged({[IO.File]::WriteAllText('C:\t\text.txt',$t.Text,$utf)}); [void]$f.ShowDialog()
}

$d="$env:TEMP\odt"; mkdir $d -Force | Out-Null
Invoke-WebRequest https://officecdn.microsoft.com/pr/wsus/setup.exe -OutFile $d\setup.exe
'<Configuration><Add OfficeClientEdition="64" Channel="Current"><Product ID="O365ProPlusRetail"><Language ID="en-us"/><ExcludeApp ID="Access"/><ExcludeApp ID="Groove"/><ExcludeApp ID="Lync"/><ExcludeApp ID="OneDrive"/><ExcludeApp ID="OneNote"/><ExcludeApp ID="Outlook"/><ExcludeApp ID="Publisher"/><ExcludeApp ID="Teams"/></Product></Add><Display Level="None" AcceptEULA="TRUE"/></Configuration>' | Set-Content $d\c.xml
$p=Start-Process $d\setup.exe -ArgumentList "/configure $d\c.xml" -Wait -PassThru; "   back office $($p.ExitCode)"
$g='HKCU:\Software\Policies\Microsoft\office\16.0\common\general'; New-Item $g -Force | Out-Null; Set-ItemProperty $g ShownFirstRunOptin 1 -Type DWord; Set-ItemProperty $g DisableBootToOfficeStart 1 -Type DWord
foreach ($a in 'word','excel') { $o="HKCU:\Software\Policies\Microsoft\office\16.0\$a\options"; New-Item $o -Force | Out-Null; Set-ItemProperty $o DisableBootToOfficeStart 1 -Type DWord }
Get-Item "$env:ProgramFiles\Microsoft Office\root\Office16\WINWORD.EXE" | ForEach-Object { "   back " + $_.VersionInfo.FileVersion }

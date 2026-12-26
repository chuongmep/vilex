Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @"
using System; using System.Runtime.InteropServices;
public class K {
 [DllImport("user32.dll")] static extern void keybd_event(byte v, byte s, uint f, UIntPtr e);
 [DllImport("user32.dll")] static extern uint MapVirtualKey(uint c, uint t);
 [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
 [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h, int x, int y, int w, int t, bool r);
 [DllImport("user32.dll")] static extern void mouse_event(uint f, int x, int y, uint d, UIntPtr e);
 public static void Click(){ mouse_event(2,0,0,0,UIntPtr.Zero); System.Threading.Thread.Sleep(60); mouse_event(4,0,0,0,UIntPtr.Zero);}
 [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
 [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr FindWindow(string c, string n);
 [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
 public static void Press(byte v){ byte s=(byte)MapVirtualKey(v,0); keybd_event(v,s,0,UIntPtr.Zero); keybd_event(v,s,2,UIntPtr.Zero); System.Threading.Thread.Sleep(70);} }
"@
function Keys($s) { $s.ToCharArray() | % { [K]::Press([byte][int]$_) }; Start-Sleep 1 }
function Shot($n) { $b = New-Object Drawing.Bitmap 760, 470; $g = [Drawing.Graphics]::FromImage($b); $g.CopyFromScreen(20, 20, 0, 0, $b.Size); $b.Save("$PWD\out\$n.png") }
function Menu { [K]::SetCursorPos(400, 130) | Out-Null; [K]::PostMessage([K]::FindWindow("Vilex", "Vilex"), 0x8001, [IntPtr]::Zero, [IntPtr]0x0205) | Out-Null; Start-Sleep 2 }
mkdir out -Force | Out-Null
$k = 'HKCU:\Software\Microsoft\Notepad'; New-Item $k -Force | Out-Null; Set-ItemProperty $k iPointSize 220; Set-ItemProperty $k lfFaceName 'Segoe UI'
mkdir "$env:APPDATA\vilex" -Force | Out-Null; [IO.File]::WriteAllText("$env:APPDATA\vilex\cai-dat.txt", "bat=1`nkieu-go=mix`n")
(New-Object -ComObject Shell.Application).MinimizeAll(); Start-Sleep 1
$v = Start-Process "$PWD\desktop\target\debug\vilex.exe" --an -PassThru; Start-Sleep 4
$n = Start-Process notepad -PassThru; Start-Sleep 3; $h = $n.MainWindowHandle
[K]::MoveWindow($h, 40, 40, 700, 430, $true) | Out-Null; [K]::SetForegroundWindow($h) | Out-Null; Start-Sleep 1
Keys "TOOI GOX TIEENGS VIEETJ "; Shot 1-on
Menu; Shot 2-menu
[K]::SetCursorPos(465, 293) | Out-Null; Start-Sleep 1; Shot 3-choose; [K]::Click(); Start-Sleep 1
[K]::SetForegroundWindow($h) | Out-Null; Start-Sleep 1; [K]::Press(0x0D); Keys "TOOI GOX TIEENGS VIEETJ "; Shot 4-off
Menu; Shot 5-checked
Get-Content "$env:APPDATA\vilex\cai-dat.txt"
[K]::SetCursorPos(465, 293) | Out-Null; Start-Sleep 1; [K]::Click(); Start-Sleep 1
[K]::SetForegroundWindow($h) | Out-Null; Start-Sleep 1; [K]::Press(0x0D); Keys "TOOI GOX TIEENGS VIEETJ "; Shot 6-again
"after"; Get-Content "$env:APPDATA\vilex\cai-dat.txt"
$v.Kill(); $n.Kill()

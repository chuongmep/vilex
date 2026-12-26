param($label)
Add-Type -AssemblyName System.Windows.Forms
Add-Type @"
using System; using System.Runtime.InteropServices;
public class K {
 [DllImport("user32.dll")] public static extern void keybd_event(byte v, byte s, uint f, UIntPtr e);
 [DllImport("user32.dll")] public static extern uint MapVirtualKey(uint c, uint t);
 [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
 public static void Press(byte v){ byte s=(byte)MapVirtualKey(v,0); keybd_event(v,s,0,UIntPtr.Zero); keybd_event(v,s,2,UIntPtr.Zero);} }
"@
$f = New-Object Windows.Forms.Form; $f.TopMost = $true
$t = New-Object Windows.Forms.TextBox; $f.Controls.Add($t)
$keys = 'VIEETJ NAM '.ToCharArray(); $script:n = -20
$timer = New-Object Windows.Forms.Timer; $timer.Interval = 80
$timer.Add_Tick({
  if ($script:n -ge 0 -and $script:n -lt $keys.Length) { [K]::Press([byte][int]$keys[$script:n]) }
  if ($script:n -eq $keys.Length + 15) { $f.Close() }
  $script:n++ })
$f.Add_Shown({ $f.Activate(); [K]::SetForegroundWindow($f.Handle) | Out-Null; $t.Focus(); $timer.Start() }); [void]$f.ShowDialog()
$codes = ($t.Text.ToCharArray() | ForEach-Object { '{0:x}' -f [int]$_ }) -join ' '
"$label => [$($t.Text)] $codes"

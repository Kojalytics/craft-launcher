# Temporary: pictures and measurements of the real installer and launcher on Windows.
param([string] $Msi, [string] $Out)
$ErrorActionPreference = 'Continue'
New-Item -ItemType Directory -Force $Out | Out-Null
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
Add-Type @'
using System; using System.Text; using System.Collections.Generic; using System.Runtime.InteropServices;
public class Win { public IntPtr H; public uint Pid; public string Title, Class; public int L, T, W, B; public bool Visible; public uint Ex;
  public override string ToString() { return string.Format("{0} pid {1} [{2}] '{3}' {4},{5} {6}x{7} visible={8} ex=0x{9:X}", H, Pid, Class, Title, L, T, W, B, Visible, Ex); } }
public static class U {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [StructLayout(LayoutKind.Sequential)] public struct NID { public uint cb; public IntPtr hWnd; public uint uID; public Guid g; }
  delegate bool Proc(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumWindows(Proc p, IntPtr l);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowTextW(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassNameW(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] static extern int GetWindowLongW(IntPtr h, int i);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] static extern void mouse_event(uint f, int x, int y, uint d, UIntPtr e);
  [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("shell32.dll")] static extern int Shell_NotifyIconGetRect(ref NID id, out RECT r);
  public static List<Win> All() { var all = new List<Win>(); EnumWindows((h, l) => { var t = new StringBuilder(300); var c = new StringBuilder(300); RECT r; uint p;
      GetWindowTextW(h, t, 300); GetClassNameW(h, c, 300); GetWindowRect(h, out r); GetWindowThreadProcessId(h, out p);
      all.Add(new Win { H = h, Pid = p, Title = t.ToString(), Class = c.ToString(), L = r.L, T = r.T, W = r.R - r.L, B = r.B - r.T, Visible = IsWindowVisible(h), Ex = (uint)GetWindowLongW(h, -20) }); return true; }, IntPtr.Zero); return all; }
  public static void Click(int x, int y) { SetCursorPos(x, y); System.Threading.Thread.Sleep(120); mouse_event(2, 0, 0, 0, UIntPtr.Zero); System.Threading.Thread.Sleep(60); mouse_event(4, 0, 0, 0, UIntPtr.Zero); }
  public static string Icon(IntPtr h) { for (uint id = 0; id < 8; id++) { var n = new NID { cb = (uint)Marshal.SizeOf(typeof(NID)), hWnd = h, uID = id }; RECT r; if (Shell_NotifyIconGetRect(ref n, out r) == 0) return r.L + "," + r.T + "," + (r.R - r.L) + "," + (r.B - r.T) + "," + id; } return ""; }
}
'@
[void][U]::SetProcessDPIAware()
$screen = [System.Windows.Forms.SystemInformation]::VirtualScreen
Write-Output "screen $screen, Windows $([Environment]::OSVersion.Version), $((Get-CimInstance Win32_VideoController).Name -join ', ')"
function Shot([string] $Name, $W) {
  $r = if ($W) { New-Object System.Drawing.Rectangle $W.L, $W.T, $W.W, $W.B } else { $screen }
  $bmp = New-Object System.Drawing.Bitmap $r.Width, $r.Height
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  try { $g.CopyFromScreen($r.X, $r.Y, 0, 0, $bmp.Size) } catch { Write-Output "no picture ${Name}: $_" }
  $g.Dispose(); $bmp.Save((Join-Path $Out "$Name.png")); $bmp.Dispose()
}
function Keys([string] $K) { [System.Windows.Forms.SendKeys]::SendWait($K) }
function Wait-Win([scriptblock] $Test, [int] $Ms = 15000) {
  $t = [Diagnostics.Stopwatch]::StartNew()
  while ($t.ElapsedMilliseconds -lt $Ms) { $w = [U]::All() | Where-Object $Test | Select-Object -First 1; if ($w) { return $w }; Start-Sleep -Milliseconds 15 }
}

# ---- the setup wizard in every language ----
Get-ChildItem packaging/windows/*.wxl | ForEach-Object {
  $culture = ([xml](Get-Content -Raw -Encoding utf8 $_)).WixLocalization.Culture
  $lcid = [Globalization.CultureInfo]::GetCultureInfo($culture).LCID
  $a = @('/i', "`"$Msi`""); if ($lcid -ne 1033) { $a += "TRANSFORMS=:$lcid" }
  $p = Start-Process msiexec.exe -ArgumentList $a -PassThru
  $w = Wait-Win { $_.Class -eq 'MsiDialogCloseClass' -and $_.Visible -and $_.Pid -eq $p.Id -and $_.W -gt 400 }
  if (-not $w) { Write-Output "no wizard for $culture"; Shot "setup-$culture-none"; Stop-Process $p -Force -ErrorAction SilentlyContinue; return }
  Start-Sleep -Milliseconds 900
  foreach ($page in 1..3) {
    $w = [U]::All() | Where-Object { $_.Class -eq 'MsiDialogCloseClass' -and $_.Visible -and $_.Pid -eq $p.Id -and $_.W -gt 400 } | Select-Object -First 1
    [void][U]::SetForegroundWindow($w.H); Start-Sleep -Milliseconds 250
    Shot "setup-$culture-$page" $w
    if ($page -lt 3) { Keys '{ENTER}'; Start-Sleep -Milliseconds 700 }
  }
  Stop-Process $p -Force; Start-Sleep -Milliseconds 300
}

# ---- which language Windows picks by itself ----
foreach ($c in 'de-DE', 'de-AT', 'de-CH', 'fr-FR', 'fr-CA', 'es-MX', 'pt-PT', 'it-IT') {
  Set-Culture $c
  $log = Join-Path $Out "pick-$c.log"
  Start-Process msiexec.exe -ArgumentList '/i', "`"$Msi`"", '/qn', '/norestart', '/l*v', "`"$log`"" -Wait
  $m = Select-String -Path $log -Pattern 'Property\([SC]\): ProductLanguage = (\d+)' | Select-Object -Last 1
  Write-Output "region ${c}: ProductLanguage $($m.Matches[0].Groups[1].Value)"
  Start-Process msiexec.exe -ArgumentList '/x', "`"$Msi`"", '/qn', '/norestart' -Wait
  Remove-Item $log
}
Set-Culture en-US

# ---- the launcher ----
Start-Process msiexec.exe -ArgumentList '/i', "`"$Msi`"", '/qn', '/norestart' -Wait
$exe = Join-Path $env:LOCALAPPDATA 'Programs\Kojalytics Launcher\artcraft-launcher.exe'
Write-Output "exe $((Get-Item $exe).Length / 1MB) MB"
$data = Join-Path $env:LOCALAPPDATA 'Kojalytics Launcher'
function Start-App([string] $Tag, [string[]] $With) {
  $t = [Diagnostics.Stopwatch]::StartNew()
  $script:app = if ($With) { Start-Process $exe -ArgumentList $With -PassThru } else { Start-Process $exe -PassThru }
  if ($With) { return }
  $w = Wait-Win { $_.Pid -eq $script:app.Id -and $_.Visible -and $_.W -gt 600 }
  Write-Output "${Tag}: window after $($t.ElapsedMilliseconds) ms: $w"
  Start-Sleep -Milliseconds 400; Shot "$Tag-first"; Start-Sleep 6; Shot $Tag
}
Start-App 'start-en'
Get-ChildItem $data -Recurse -Filter *.log -ErrorAction SilentlyContinue | ForEach-Object { Get-Content $_.FullName -Tail 20 }
$app.Refresh(); $c0 = $app.TotalProcessorTime; Start-Sleep 10; $app.Refresh()
Write-Output "idle: $(($app.TotalProcessorTime - $c0).TotalMilliseconds) ms CPU in 10 s, $([math]::Round($app.WorkingSet64 / 1MB)) MB working set, $([math]::Round($app.PrivateMemorySize64 / 1MB)) MB private"
foreach ($i in 1..3) { Stop-Process $app -Force; Start-Sleep 1; $t = [Diagnostics.Stopwatch]::StartNew(); $script:app = Start-Process $exe -PassThru; $w = Wait-Win { $_.Pid -eq $script:app.Id -and $_.Visible -and $_.W -gt 600 }; Write-Output "warm start ${i}: $($t.ElapsedMilliseconds) ms"; Start-Sleep 2 }
# A second start finds the first.
$second = Start-Process $exe -PassThru; Start-Sleep 2; Write-Output "second start ended by itself: $($second.HasExited)"

# ---- Blitz ----
Stop-Process $app -Force; Start-Sleep 1
Set-WinUserLanguageList -LanguageList de-DE, en-US -Force
Start-App 'start-de'
Get-ChildItem 'HKCU:\Control Panel\NotifyIconSettings' -ErrorAction SilentlyContinue | ForEach-Object {
  $e = (Get-ItemProperty $_.PSPath).ExecutablePath
  if ($e -like '*artcraft-launcher.exe') { Set-ItemProperty $_.PSPath IsPromoted 1 -Type DWord; Write-Output "icon promoted: $e" } }
Start-Sleep 2
$tray = [U]::All() | Where-Object { $_.Class -eq 'tray_icon_app' -and $_.Pid -eq $app.Id } | Select-Object -First 1
$icon = [U]::Icon($tray.H); Write-Output "tray window $tray, icon at $icon"
function Blitz { [U]::All() | Where-Object { $_.Pid -eq $app.Id -and $_.Title -eq 'Koja Office' } | Select-Object -First 1 }
function Front { $f = [U]::GetForegroundWindow(); ([U]::All() | Where-Object { $_.H -eq $f } | Select-Object -First 1) }
function Click-Icon {
  if ($icon) { $x, $y, $w, $h, $id = $icon -split ',' | ForEach-Object { [int]$_ }; [U]::Click($x + $w / 2, $y + $h / 2) }
  else { [void][U]::PostMessageW($tray.H, 6002, [IntPtr]1, [IntPtr]0x201); [void][U]::PostMessageW($tray.H, 6002, [IntPtr]1, [IntPtr]0x202) }
}
function State([string] $What) { Write-Output "${What}: blitz $(Blitz); front $(Front)" }
State 'before'
$main = [U]::All() | Where-Object { $_.Pid -eq $app.Id -and $_.Visible -and $_.W -gt 600 } | Select-Object -First 1
foreach ($round in 'main-open', 'main-hidden') {
  if ($round -eq 'main-hidden') { [void][U]::PostMessageW($main.H, 0x10, [IntPtr]::Zero, [IntPtr]::Zero); Start-Sleep 2; State 'main closed'; Shot "blitz-$round-before" }
  $t = [Diagnostics.Stopwatch]::StartNew(); Click-Icon
  while (-not (Blitz).Visible -and $t.ElapsedMilliseconds -lt 4000) { Start-Sleep -Milliseconds 5 }
  Write-Output "$round open after $($t.ElapsedMilliseconds) ms (180 ms of it the click)"
  Start-Sleep -Milliseconds 700; State "$round opened"; Shot "blitz-$round"
  Keys 'vid'; Start-Sleep -Milliseconds 700; Shot "blitz-$round-vid"
  Keys '{ESC}'; Start-Sleep -Milliseconds 500; State "$round Esc once"
  Keys '{ESC}'; Start-Sleep -Milliseconds 700; State "$round Esc twice"
  Click-Icon; Start-Sleep 1; State "$round opened again"
  Click-Icon; Start-Sleep 1; State "$round clicked the icon while open"; Shot "blitz-$round-toggled"
  Click-Icon; Start-Sleep 1; [U]::Click(40, 300); Start-Sleep 1; State "$round clicked elsewhere"; Shot "blitz-$round-elsewhere"
}
Start-Process $exe; Start-Sleep 2; State 'started again while hidden'; Shot 'again'
Stop-Process $app -Force; Start-Sleep 1
Start-App 'hidden' @('--hidden'); Start-Sleep 4; Write-Output 'hidden start, visible windows:'; [U]::All() | Where-Object { $_.Pid -eq $app.Id -and $_.Visible } | ForEach-Object { "  $_" }
Stop-Process $app -Force
# The other languages, each on a Windows set to it.
foreach ($l in 'fr-FR', 'ja-JP', 'it-IT') { Set-WinUserLanguageList -LanguageList $l, en-US -Force; Start-App "start-$l"; Stop-Process $app -Force; Start-Sleep 1 }
Set-WinUserLanguageList -LanguageList en-US -Force
Start-Process msiexec.exe -ArgumentList '/x', "`"$Msi`"", '/qn', '/norestart' -Wait

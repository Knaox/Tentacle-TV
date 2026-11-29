# Ce que Windows dit des fenêtres d'un processus — preuve que le banc ne passe pas devant l'utilisateur.
#   powershell -NoProfile -ExecutionPolicy Bypass -File apps/desktop/bench/window-win.ps1 -AppPid <pid>
#   powershell -NoProfile -ExecutionPolicy Bypass -File apps/desktop/bench/window-win.ps1 -Foreground
# Sort : la fenêtre de premier plan (son processus), puis pour chaque fenêtre de premier niveau du
# processus : visible, rectangle, styles étendus (TOPMOST, TOOLWINDOW, APPWINDOW), et si son rectangle
# touche un écran. Aucun titre ni contenu de fenêtre d'un AUTRE processus n'est lu.
param([int]$AppPid = 0, [switch]$Foreground)
Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class BenchWin {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  public delegate bool EnumProc(IntPtr h, IntPtr p);
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc f, IntPtr p);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll", EntryPoint="GetWindowLongPtrW")] public static extern IntPtr GetLong(IntPtr h, int i);
  [DllImport("user32.dll")] public static extern IntPtr MonitorFromRect(ref RECT r, uint flags);
  public static List<IntPtr> Of(uint pid) {
    var found = new List<IntPtr>();
    EnumWindows((h, p) => { uint w; GetWindowThreadProcessId(h, out w); if (w == pid) found.Add(h); return true; }, IntPtr.Zero);
    return found;
  }
}
"@
$fg = [BenchWin]::GetForegroundWindow()
[uint32]$fgPid = 0
[void][BenchWin]::GetWindowThreadProcessId($fg, [ref]$fgPid)
$fgName = (Get-Process -Id $fgPid -ErrorAction SilentlyContinue).ProcessName
"premier plan : hwnd=$fg pid=$fgPid ($fgName)"
if ($Foreground -or $AppPid -eq 0) { return }
foreach ($h in [BenchWin]::Of([uint32]$AppPid)) {
  $r = New-Object BenchWin+RECT
  [void][BenchWin]::GetWindowRect($h, [ref]$r)
  $ex = [int64][BenchWin]::GetLong($h, -20)
  $onScreen = [BenchWin]::MonitorFromRect([ref]$r, 0) -ne [IntPtr]::Zero
  $flags = @()
  if ($ex -band 0x8) { $flags += "TOPMOST" }
  if ($ex -band 0x80) { $flags += "TOOLWINDOW" }
  if ($ex -band 0x40000) { $flags += "APPWINDOW" }
  "fenêtre hwnd=$h visible=$([BenchWin]::IsWindowVisible($h)) rect=($($r.L),$($r.T))-($($r.R),$($r.B)) sur_un_ecran=$onScreen styles=[$($flags -join ',')] premier_plan=$($h -eq $fg)"
}

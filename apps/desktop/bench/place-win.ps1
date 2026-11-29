# Déplace la fenêtre visible d'un processus de banc, SOUS toutes les autres, sans l'activer (diagnostic).
#   powershell -NoProfile -ExecutionPolicy Bypass -File apps/desktop/bench/place-win.ps1 -AppPid <pid> -X 0 -Y 0
param([int]$AppPid, [int]$X, [int]$Y)
Add-Type -TypeDefinition @"
using System; using System.Runtime.InteropServices;
public static class BenchPlace {
  public delegate bool EnumProc(IntPtr h, IntPtr p);
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc f, IntPtr p);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int cx, int cy, uint f);
  public static int Move(uint pid, int x, int y) {
    int n = 0;
    EnumWindows((h, p) => { uint w; GetWindowThreadProcessId(h, out w);
      if (w == pid && IsWindowVisible(h)) { SetWindowPos(h, new IntPtr(1), x, y, 0, 0, 0x0001 | 0x0010); n++; } return true; }, IntPtr.Zero);
    return n;
  }
}
"@
"déplacées : $([BenchPlace]::Move([uint32]$AppPid, $X, $Y))"

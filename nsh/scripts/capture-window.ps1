<#
.SYNOPSIS
  抓取 NSH 岛窗口（默认 focusd-island-host 的 NshWindow）的真实像素截图。

.DESCRIPTION
  唯一允许使用的抓图方式。严禁改用 PrintWindow 从非 DPI-aware 进程抓图：
  非 DPI-aware 进程眼里 125% 缩放的 775x525 窗口只有 620x420，按这个虚拟矩形
  CopyFromScreen 只会截到左上角 80%，右侧工具按钮、右边框全部丢失，看起来像
  "元素被裁到窗口外"，实际是抓图工具造成的假象（2026-11-30 排查结论）。

  本脚本先 SetProcessDpiAwarenessContext(-4)（PER_MONITOR_AWARE_V2），
  再用 EnumWindows 按窗口类找句柄（不能用 MainWindowHandle：同一进程还有
  airsnip.hidden / FocusdIslandHost / IME 等隐藏窗口），最后按 GetWindowRect
  的物理矩形 1:1 CopyFromScreen，并打印 4 个尺寸用于核对契约。

.EXAMPLE
  powershell -NoProfile -ExecutionPolicy Bypass -File nsh/scripts/capture-window.ps1 -Out docs/assets/nsh-ui-parity/round2/y125-expanded.png -Expanded
#>
param(
  [Parameter(Mandatory = $true)][string]$Out,
  [switch]$Expanded,
  [switch]$Keep,
  [int]$Wait = 1000,
  [string]$ProcessName = 'focusd-island-host',
  [string]$ClassName = 'NshWindow'
)

Add-Type -AssemblyName System.Drawing
if (-not ('NshCapture' -as [type])) {
Add-Type @"
using System;
using System.Text;
using System.Runtime.InteropServices;
public class NshCapture {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
  public delegate bool EnumProc(IntPtr h, IntPtr p);
  [DllImport("user32.dll")] public static extern IntPtr SetProcessDpiAwarenessContext(IntPtr ctx);
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr p);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] public static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int cx, int cy, uint flags);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern IntPtr MonitorFromWindow(IntPtr h, uint flags);
  [DllImport("shcore.dll")] public static extern int GetDpiForMonitor(IntPtr m, int type, out uint x, out uint y);
  [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
}
"@
}

# 必须在任何取窗口坐标之前调用，否则后面全是虚拟坐标。
[void][NshCapture]::SetProcessDpiAwarenessContext([IntPtr](-4))

$proc = Get-Process -Name $ProcessName -ErrorAction SilentlyContinue | Select-Object -First 1
if ($Keep -and -not $proc) { throw "进程 $ProcessName 未运行，-Keep 需要它已经在跑" }
if (-not $Keep) {
  if ($proc) { $proc | Stop-Process -Force }
  Start-Sleep -Milliseconds 600
  $exe = Join-Path $PSScriptRoot '..\host\target\debug\focusd-island-host.exe'
  Start-Process (Resolve-Path $exe)
  Start-Sleep -Seconds 3
  $proc = Get-Process -Name $ProcessName | Select-Object -First 1
}

$script:target = [IntPtr]::Zero
$ownerIdTarget = [uint32]$proc.Id
$callback = [NshCapture+EnumProc]{
  param($h, $p)
  $ownerId = [uint32]0
  [void][NshCapture]::GetWindowThreadProcessId($h, [ref]$ownerId)
  if ($ownerId -eq $ownerIdTarget) {
    $name = New-Object System.Text.StringBuilder 256
    [void][NshCapture]::GetClassName($h, $name, 256)
    if ($name.ToString() -eq $ClassName) { $script:target = $h }
  }
  return $true
}
[void][NshCapture]::EnumWindows($callback, [IntPtr]::Zero)
if ($script:target -eq [IntPtr]::Zero) { throw "找不到类名为 $ClassName 的窗口" }

# 置顶 + 显示：贴边收起或托盘隐藏状态下抓到的空图会误导判断。
[void][NshCapture]::SetWindowPos($script:target, [IntPtr](-1), 0, 0, 0, 0, 0x0043)
[void][NshCapture]::SetForegroundWindow($script:target)
Start-Sleep -Milliseconds 250

# The page dots only exist in the expanded card, and their colours are the only
# saturated pixels in the header band. Checking them, rather than the window
# size, is what catches the "window already expanded while the surface still
# draws the collapsed capsule" mismatch.
function Test-ExpandedContent {
  $size = Get-ClientSize
  $win = New-Object NshCapture+RECT
  [void][NshCapture]::GetWindowRect($script:target, [ref]$win)
  $w = $size[0]
  $h = $size[1]
  if ($w -lt 200 -or $h -lt 100) { return $false }
  $shot = New-Object System.Drawing.Bitmap $w, $h
  $g = [System.Drawing.Graphics]::FromImage($shot)
  $g.CopyFromScreen($win.Left, $win.Top, 0, 0, $shot.Size)
  $g.Dispose()
  $found = $false
  for ($x = [int]($w * 0.13); $x -lt [int]($w * 0.40) -and -not $found; $x += 2) {
    for ($y = [int]($h * 0.02); $y -lt [int]($h * 0.10); $y += 2) {
      $p = $shot.GetPixel($x, $y)
      $spread = [math]::Max($p.R, [math]::Max($p.G, $p.B)) - [math]::Min($p.R, [math]::Min($p.G, $p.B))
      if ($spread -gt 60) { $found = $true; break }
    }
  }
  $shot.Dispose()
  return $found
}

function Get-ClientSize {
  $r = New-Object NshCapture+RECT
  [void][NshCapture]::GetClientRect($script:target, [ref]$r)
  return @(($r.Right - $r.Left), ($r.Bottom - $r.Top))
}

# Ctrl+Shift+I 切换展开。展开态用两个信号一起判定：客户区宽度对上，且页点
# 真的画出来了——只看宽度会把"窗口放大了但内容还停在收起胶囊"当成成功。
$wantWidth = if ($Expanded) { 620 } else { 320 }
for ($i = 0; $i -lt 3; $i++) {
  $expected = [int][math]::Round($wantWidth * ([NshCapture]::GetDpiForWindow($script:target) / 96.0))
  $sizeOk = (Get-ClientSize)[0] -eq $expected
  if ($sizeOk -and (-not $Expanded -or (Test-ExpandedContent))) { break }
  [NshCapture]::keybd_event(0x11, 0, 0, [UIntPtr]::Zero)
  [NshCapture]::keybd_event(0x10, 0, 0, [UIntPtr]::Zero)
  [NshCapture]::keybd_event(0x49, 0, 0, [UIntPtr]::Zero)
  [NshCapture]::keybd_event(0x49, 0, 2, [UIntPtr]::Zero)
  [NshCapture]::keybd_event(0x10, 0, 2, [UIntPtr]::Zero)
  [NshCapture]::keybd_event(0x11, 0, 2, [UIntPtr]::Zero)
  Start-Sleep -Milliseconds 900
}
Start-Sleep -Milliseconds $Wait

$win = New-Object NshCapture+RECT
[void][NshCapture]::GetWindowRect($script:target, [ref]$win)
$client = New-Object NshCapture+RECT
[void][NshCapture]::GetClientRect($script:target, [ref]$client)
$winW = $win.Right - $win.Left
$winH = $win.Bottom - $win.Top
$clientW = $client.Right - $client.Left
$clientH = $client.Bottom - $client.Top
$windowDpi = [NshCapture]::GetDpiForWindow($script:target)
$monX = [uint32]0
$monY = [uint32]0
$mon = [NshCapture]::MonitorFromWindow($script:target, 2)
[void][NshCapture]::GetDpiForMonitor($mon, 0, [ref]$monX, [ref]$monY)

$bitmap = New-Object System.Drawing.Bitmap $winW, $winH
$graphics = [System.Drawing.Graphics]::FromImage($bitmap)
$graphics.CopyFromScreen($win.Left, $win.Top, 0, 0, $bitmap.Size)
$graphics.Dispose()
$dir = Split-Path -Parent $Out
if ($dir -and -not (Test-Path $dir)) { New-Item -ItemType Directory -Path $dir | Out-Null }
$bitmap.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)
$bitmap.Dispose()

$scale = $windowDpi / 96.0
$state = if ($clientW -eq [int][math]::Round(320 * $scale)) { 'collapsed' } else { 'expanded' }
$logicalW = [math]::Round($winW / $scale, 1)
$logicalH = [math]::Round($winH / $scale, 1)
$expectedW = if ($Expanded) { 620 } else { 320 }
$ok = if ($logicalW -eq $expectedW) { 'ok' } else { "MISMATCH expected $expectedW" }
"state=$state monitor_dpi=$monX window_dpi=$windowDpi client=${clientW}x${clientH} window=${winW}x${winH} logical=${logicalW}x${logicalH} $ok out=$Out"

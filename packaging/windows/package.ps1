<#
.SYNOPSIS
  Build, sign and package Kojalytics Launcher for Windows.

.DESCRIPTION
  Produces, in $env:DIST (default: dist/release):
    artcraft-launcher-<version>-windows-<arch>.msi            per-user installer (WiX v5); its setup wizard speaks English,
                                                              and German on German Windows (embedded language transform)
    Kojalytics-Launcher.msi                                   the same MSI (x64) under the name kojalytics.com links to
    artcraft-launcher-<version>-windows-<arch>-portable.zip   artcraft-launcher.exe + portable.txt

  The binary links the C runtime statically (+crt-static), so neither the MSI nor the portable
  zip needs the Visual C++ redistributable. Signing is delegated to sign.ps1 (skipped with a
  warning when no signing secrets are set).

  Needs: Rust (MSVC toolchain + the target), the Windows SDK (rc.exe, signtool.exe),
  and WiX v5: dotnet tool install --global wix --version 5.0.2
             wix extension add -g WixToolset.UI.wixext/5.0.2 WixToolset.Util.wixext/5.0.2

.EXAMPLE
  pwsh packaging/windows/package.ps1 -Arch x64
  pwsh packaging/windows/package.ps1 -Arch x86 -SkipBuild
  pwsh packaging/windows/package.ps1 -Arch arm64     # cross-compiled; needs the MSVC ARM64 build tools
#>
param(
  [ValidateSet('x64', 'x86', 'arm64')] [string] $Arch = 'x64',
  [switch] $SkipBuild
)
$ErrorActionPreference = 'Stop'
$Root = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path

# ---- app-specific values ----------------------------------------------------------------------
$Pkg = 'artcraft-launcher'          # cargo package and binary
$AppName = 'Kojalytics Launcher'    # display name

function Invoke-Native([string] $What, [scriptblock] $Block) {
  Write-Output "==> $What"
  & $Block
  if ($LASTEXITCODE -ne 0) { throw "$What failed with exit code $LASTEXITCODE" }
}

# The version lives in one place: [workspace.package] version in the root Cargo.toml.
$Version = $env:ARTCRAFT_LAUNCHER_VERSION
if (-not $Version) {
  $inPkg = $false
  foreach ($line in Get-Content (Join-Path $Root 'Cargo.toml')) {
    if ($line -match '^\s*\[') { $inPkg = ($line.Trim() -eq '[workspace.package]'); continue }
    if ($inPkg -and $line -match '^\s*version\s*=\s*"([^"]+)"') { $Version = $Matches[1]; break }
  }
}
if (-not $Version) { throw 'could not read [workspace.package] version from Cargo.toml' }
# MSI ProductVersion is numeric (major.minor.build); pre-release tags are dropped there.
$MsiVersion = ($Version -split '-')[0]

$Target = switch ($Arch) { 'x64' { 'x86_64-pc-windows-msvc' } 'x86' { 'i686-pc-windows-msvc' } 'arm64' { 'aarch64-pc-windows-msvc' } }
$Dist = if ($env:DIST) { $env:DIST } else { Join-Path $Root 'dist\release' }
$TargetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $Root 'target' }
New-Item -ItemType Directory -Force -Path $Dist | Out-Null

if (-not $env:ARTCRAFT_LAUNCHER_BUILD_SHA) { $env:ARTCRAFT_LAUNCHER_BUILD_SHA = (git -C $Root rev-parse HEAD 2>$null) }
if (-not $env:ARTCRAFT_LAUNCHER_BUILD_DATE) { $env:ARTCRAFT_LAUNCHER_BUILD_DATE = (Get-Date).ToUniversalTime().ToString('yyyy-MM-dd') }

Write-Output "$AppName $Version for Windows $Arch ($Target)"

if (-not $SkipBuild) {
  # Static CRT: no VC++ redistributable needed. Scoped to the target so host build scripts and
  # proc-macros are unaffected.
  $flagVar = 'CARGO_TARGET_' + ($Target.ToUpper() -replace '-', '_') + '_RUSTFLAGS'
  [Environment]::SetEnvironmentVariable($flagVar, '-C target-feature=+crt-static')
  # Fail the build (rather than warn) if the icon/VERSIONINFO can't be embedded.
  $env:ARTCRAFT_LAUNCHER_REQUIRE_WINRES = '1'
  Invoke-Native "cargo build ($Target)" { cargo build --release --locked -p $Pkg --target $Target }
}

$Bin = Join-Path $TargetDir "$Target\release"
$Exe = "$Pkg.exe"

# Check the PE header before packaging. Machine (COFF header) must match -Arch, so an x64 build
# can never ship labelled arm64. Subsystem (optional header) must be 2 = Windows GUI, so no
# console window opens with the launcher.
function Get-PeHeader([string] $Path) {
  $bytes = [System.IO.File]::ReadAllBytes($Path)
  $pe = [BitConverter]::ToInt32($bytes, 0x3C)
  return @{ Machine = [BitConverter]::ToUInt16($bytes, $pe + 4); Subsystem = [BitConverter]::ToUInt16($bytes, $pe + 0x5C) }
}
$Machine = switch ($Arch) { 'x64' { 0x8664 } 'x86' { 0x14C } 'arm64' { 0xAA64 } }
$h = Get-PeHeader (Join-Path $Bin $Exe)
if ($h.Machine -ne $Machine) { throw "$Exe is for machine 0x$('{0:X}' -f $h.Machine), expected 0x$('{0:X}' -f $Machine) ($Arch)" }
if ($h.Subsystem -ne 2) { throw "$Exe has PE subsystem $($h.Subsystem), expected 2 (Windows GUI)" }
Write-Output "ok ${Exe}: $Arch, PE subsystem $($h.Subsystem)"

$Stage = Join-Path $TargetDir "windows-package\$Arch"
Remove-Item -Recurse -Force $Stage -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path $Stage | Out-Null
Copy-Item (Join-Path $Bin $Exe) $Stage

& (Join-Path $PSScriptRoot 'sign.ps1') (Join-Path $Stage $Exe)

# ---- MSI ---------------------------------------------------------------------------------------
# The setup wizard's art, drawn here (System.Drawing) so the MSI shows Kojalytics rather than WiX's
# stock bitmaps. Both must be 24-bit BMPs:
#   - dialog, 493x312: the Welcome and Finish pages' backdrop. Their text sits on the right, so
#     that stays white; the left panel is ours: the launcher icon, the white Kojalytics logo, a mono
#     "Launcher" label and the Koja apps' icons in a hairline grid.
#   - banner, 493x58: across the top of the inner pages. The page title is drawn over its left
#     side, so that stays white; the right end is a dark cell with the mark.
function New-InstallerArt([string] $BannerOut, [string] $DialogOut) {
  Add-Type -AssemblyName System.Drawing
  $ink = [System.Drawing.ColorTranslator]::FromHtml('#121316')
  $accent = [System.Drawing.ColorTranslator]::FromHtml('#6366f1')
  $muted = [System.Drawing.Color]::FromArgb(153, 242, 241, 238)
  $line = [System.Drawing.Color]::FromArgb(38, 242, 241, 238)
  # The Koja apps, in the launcher's order (crates/core/src/catalog.rs).
  $apps = 'photocraft', 'vectorcraft', 'filmcraft', 'lightcraft', 'pdfcraft', 'effectcraft',
    'designcraft', 'wordcraft', 'deckcraft', 'gridcraft', 'cadcraft', 'soundcraft', 'figcraft', 'mailcraft'
  $mark = [System.Drawing.Image]::FromFile((Join-Path $Root 'assets\app-icon\hicolor\256x256\apps\com.kojalytics.artcraft-launcher.png'))
  $wordmark = [System.Drawing.Image]::FromFile((Join-Path $Root 'docs\brand\kojalytics-logo-white.png'))
  $icons = $apps | ForEach-Object { [System.Drawing.Image]::FromFile((Join-Path $Root "assets\app-icons\$_.png")) }
  # The site's label face; GDI+ draws a variable font at its default instance (Regular).
  $fonts = New-Object System.Drawing.Text.PrivateFontCollection
  $fonts.AddFontFile((Join-Path $Root 'assets\fonts\GeistMono-Variable.ttf'))
  $labelFont = New-Object System.Drawing.Font $fonts.Families[0], 9, ([System.Drawing.FontStyle]::Regular), ([System.Drawing.GraphicsUnit]::Pixel)
  try {
    foreach ($spec in @(@($BannerOut, 493, 58), @($DialogOut, 493, 312))) {
      $bmp = New-Object System.Drawing.Bitmap $spec[1], $spec[2], ([System.Drawing.Imaging.PixelFormat]::Format24bppRgb)
      $g = [System.Drawing.Graphics]::FromImage($bmp)
      $panel = New-Object System.Drawing.SolidBrush $ink
      $stripe = New-Object System.Drawing.SolidBrush $accent
      try {
        $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
        $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
        $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
        $g.TextRenderingHint = [System.Drawing.Text.TextRenderingHint]::AntiAliasGridFit
        $g.Clear([System.Drawing.Color]::White)
        if ($spec[2] -eq 58) {
          $g.FillRectangle($panel, 405, 0, 88, 58)
          $g.FillRectangle($stripe, 405, 0, 2, 58)
          $g.DrawImage($mark, 431, 11, 36, 36)
        } else {
          $g.FillRectangle($panel, 0, 0, 164, 312)
          $g.FillRectangle($stripe, 162, 0, 2, 312)
          $g.DrawImage($mark, 16, 18, 44, 44)
          $g.DrawImage($wordmark, 22, 74, 120, [int](120 * $wordmark.Height / $wordmark.Width))
          # "LAUNCHER" in mono capitals, spaced like the site's labels (0.15 em).
          $brush = New-Object System.Drawing.SolidBrush $muted
          $x = 22.0
          foreach ($ch in 'LAUNCHER'.ToCharArray()) {
            $g.DrawString([string]$ch, $labelFont, $brush, $x, 101, [System.Drawing.StringFormat]::GenericTypographic)
            $x += $g.MeasureString([string]$ch, $labelFont, 100, [System.Drawing.StringFormat]::GenericTypographic).Width + 1.35
          }
          $brush.Dispose()
          # The apps, three to a row, in 36 px cells divided by hairlines (five rows fit above 312).
          $pen = New-Object System.Drawing.Pen $line, 1
          $left = 22; $top = 118; $cell = 36
          for ($i = 0; $i -lt $icons.Count; $i++) {
            $cx = $left + ($i % 3) * $cell
            $cy = $top + [math]::Floor($i / 3) * $cell
            $g.DrawRectangle($pen, $cx, $cy, $cell, $cell)
            $g.DrawImage($icons[$i], $cx + 5, $cy + 5, $cell - 10, $cell - 10)
          }
          $pen.Dispose()
        }
      } finally { $panel.Dispose(); $stripe.Dispose(); $g.Dispose() }
      $bmp.Save($spec[0], [System.Drawing.Imaging.ImageFormat]::Bmp)
      $bmp.Dispose()
    }
  } finally {
    $labelFont.Dispose(); $fonts.Dispose(); $mark.Dispose(); $wordmark.Dispose()
    $icons | ForEach-Object { $_.Dispose() }
  }
}
$Banner = Join-Path $Stage 'installer-banner.bmp'
$Dialog = Join-Path $Stage 'installer-dialog.bmp'
New-InstallerArt $Banner $Dialog

$Msi = Join-Path $Dist "$Pkg-$Version-windows-$Arch.msi"
& (Join-Path $PSScriptRoot 'check-icons.ps1')
# One MSI that speaks the launcher's eleven languages. The first culture is the MSI itself;
# every further one is built only to become a language transform, stored inside the MSI as the
# substorage named by its LCID, with all LCIDs in the Template summary property (x64;1033,1031,...).
# Windows Installer then applies the transform matching the user's Windows language by itself
# (embedded language transforms: undocumented, long relied on); every other language gets English.
# The texts live in artcraft-launcher.<culture>.wxl.
$Cultures = @(
  @{ Culture = 'en-US'; Lcid = 1033; Codepage = 1252 },
  @{ Culture = 'de-DE'; Lcid = 1031; Codepage = 1252 },
  @{ Culture = 'fr-FR'; Lcid = 1036; Codepage = 1252 },
  @{ Culture = 'es-ES'; Lcid = 3082; Codepage = 1252 },
  @{ Culture = 'pt-BR'; Lcid = 1046; Codepage = 1252 },
  @{ Culture = 'cs-CZ'; Lcid = 1029; Codepage = 1250 },
  @{ Culture = 'pl-PL'; Lcid = 1045; Codepage = 1250 },
  @{ Culture = 'hu-HU'; Lcid = 1038; Codepage = 1250 },
  @{ Culture = 'ru-RU'; Lcid = 1049; Codepage = 1251 },
  @{ Culture = 'ja-JP'; Lcid = 1041; Codepage = 932 },
  @{ Culture = 'zh-CN'; Lcid = 2052; Codepage = 936 }
)
# All builds share one product code, so a transform changes texts and ProductLanguage only. A new
# one per package run, like ProductCode="*": every build is a major upgrade of the one before.
$ProductCode = [guid]::NewGuid().ToString('B').ToUpperInvariant()
$CultureDir = Join-Path $Stage 'msi-cultures'
New-Item -ItemType Directory -Force -Path $CultureDir | Out-Null
foreach ($c in $Cultures) {
  $c.Msi = if ($c.Lcid -eq $Cultures[0].Lcid) { $Msi } else { Join-Path $CultureDir "$($c.Culture).msi" }
  Invoke-Native "wix build ($($c.Culture))" {
    wix build (Join-Path $PSScriptRoot "$Pkg.wxs") -arch $Arch `
      -ext WixToolset.UI.wixext -ext WixToolset.Util.wixext `
      -culture $c.Culture -loc (Join-Path $PSScriptRoot "$Pkg.$($c.Culture.ToLowerInvariant()).wxl") `
      -d "ProductCode=$ProductCode" -d "ProductLanguage=$($c.Lcid)" -d "Codepage=$($c.Codepage)" `
      -d "Version=$MsiVersion" -d "DisplayVersion=$Version" -d "BinDir=$Stage" -d "IconPath=$(Join-Path $Root "assets\app-icon\$Pkg.ico")" `
      -d "BannerBmp=$Banner" -d "DialogBmp=$Dialog" `
      -o $c.Msi
  }
  # wix writes its debug symbols (.wixpdb) next to the MSI; keep them out of the release assets.
  Remove-Item -Force -ErrorAction SilentlyContinue ([IO.Path]::ChangeExtension($c.Msi, '.wixpdb'))
}

# The transforms, through the Windows Installer API (as msitran.exe and the SDK's WiSubStg.vbs do).
# Every handle is released before the next open and before signing, which needs the file unlocked.
$Installer = New-Object -ComObject WindowsInstaller.Installer
function Close-Msi { foreach ($o in $args) { if ($o) { [void][Runtime.InteropServices.Marshal]::ReleaseComObject($o) } } }
foreach ($c in $Cultures | Select-Object -Skip 1) {
  $mst = Join-Path $CultureDir "$($c.Lcid).mst"
  Write-Output "==> language transform $($c.Lcid) ($($c.Culture))"
  $baseDb = $Installer.OpenDatabase($Msi, 0)    # read-only
  $langDb = $Installer.OpenDatabase($c.Msi, 0)
  [void]$langDb.GenerateTransform($baseDb, $mst)
  # Flags as `wix msi transform -t language` sets them: suppress the add/delete/update/code-page
  # errors (0x3F) and apply only to this product code (msiTransformValidationProduct).
  $langDb.CreateTransformSummaryInfo($baseDb, $mst, 0x3F, 0x2)
  Close-Msi $langDb $baseDb
  $db = $Installer.OpenDatabase($Msi, 1)        # transacted
  $view = $db.OpenView('SELECT `Name`, `Data` FROM `_Storages`')
  $view.Execute()
  $rec = $Installer.CreateRecord(2)
  $rec.StringData(1) = [string]$c.Lcid
  $rec.SetStream(2, $mst)
  $view.Modify(3, $rec)                         # msiViewModifyAssign
  $view.Close()
  $db.Commit()
  Close-Msi $rec $view $db
  Write-Output "embedded $($c.Lcid).mst ($((Get-Item $mst).Length) bytes)"
}
$db = $Installer.OpenDatabase($Msi, 1)
$summary = $db.SummaryInformation(1)
$Template = "$(($summary.Property(7) -split ';')[0]);$(($Cultures | ForEach-Object { $_.Lcid }) -join ',')"
$summary.Property(7) = $Template
$summary.Persist()
$db.Commit()
Close-Msi $summary $db
# Read it back: the Template lists every language and every transform is there.
$db = $Installer.OpenDatabase($Msi, 0)
$summary = $db.SummaryInformation(0)
$found = $summary.Property(7)
$view = $db.OpenView('SELECT `Name` FROM `_Storages`')
$view.Execute()
$storages = @(while ($rec = $view.Fetch()) { $rec.StringData(1); Close-Msi $rec })
$view.Close()
Close-Msi $view $summary $db $Installer
Write-Output "MSI Template: $found; substorages: $($storages -join ', ')"
if ($found -ne $Template) { throw "MSI Template is '$found', expected '$Template'" }
foreach ($c in $Cultures | Select-Object -Skip 1) {
  if ($storages -notcontains [string]$c.Lcid) { throw "MSI has no substorage $($c.Lcid)" }
}

Invoke-Native 'MSI shortcut icon validation (ICE50)' {
  wix msi validate $Msi -ice ICE50 -intermediateFolder (Join-Path $Stage 'msi-validation')
}
& (Join-Path $PSScriptRoot 'sign.ps1') $Msi
# kojalytics.com/download/windows points at releases/latest/download/Kojalytics-Launcher.msi.
if ($Arch -eq 'x64') { Copy-Item $Msi (Join-Path $Dist 'Kojalytics-Launcher.msi') -Force }

# ---- portable zip ------------------------------------------------------------------------------
$Portable = Join-Path $TargetDir "windows-package\$Pkg-$Version-windows-$Arch-portable"
Remove-Item -Recurse -Force $Portable -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path $Portable | Out-Null
Copy-Item (Join-Path $Stage $Exe) $Portable
foreach ($f in 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE', 'ATTRIBUTION.md') {
  $p = Join-Path $Root $f
  if (Test-Path $p) { Copy-Item $p $Portable }
}
# portable.txt beside artcraft-launcher.exe switches on portable mode: settings and the download
# cache go to KojalyticsLauncherData\ next to the exe instead of %LOCALAPPDATA%.
Copy-Item (Join-Path $PSScriptRoot 'portable.txt') $Portable
$Zip = Join-Path $Dist "$Pkg-$Version-windows-$Arch-portable.zip"
Remove-Item -Force $Zip -ErrorAction SilentlyContinue
Compress-Archive -Path $Portable -DestinationPath $Zip

Get-Item $Msi, $Zip | Format-Table Name, Length

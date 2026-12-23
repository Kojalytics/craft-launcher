# Checks what Windows knows about Koja Office after installing (-State installed) or uninstalling (-State gone) it.
# Used by .github/workflows/kojalytics-office.yml; reads PACKAGES and VERSION from there. STRICT=1 (a release) fails on
# any installed exe/dll without a valid signature: the Store requires every PE file of the product to be signed.
param([Parameter(Mandatory)][ValidateSet('installed', 'gone')][string] $State)
$ErrorActionPreference = 'Stop'

$roots = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall', 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall', 'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall'
$ours = @($roots | ForEach-Object { Get-ChildItem $_ -ErrorAction SilentlyContinue } | Get-ItemProperty | Where-Object { $_.PSObject.Properties['Publisher'] -and $_.Publisher -eq 'Kojalytics' })

if ($State -eq 'gone') {
  if ($ours) { throw "still registered after uninstall: $(($ours | ForEach-Object DisplayName) -join ', ')" }
  Write-Output 'uninstall: ok'
  return
}

$ours | ForEach-Object { Write-Output ("entry: {0} {1} hidden={2} at {3}" -f $_.DisplayName, $_.DisplayVersion, [bool]$_.SystemComponent, $_.InstallLocation) }
$packages = @($env:PACKAGES -split '\s+' | Where-Object { $_ } | ForEach-Object {
    $null, $stem, $folder, $name = ($_ -split ':') -replace '_', ' '
    [pscustomobject]@{ Stem = $stem; Folder = $folder; Name = $name }
  })
$names = @('Koja Office') + $packages.Name
$missing = @($names | Where-Object { $_ -notin $ours.DisplayName })
if ($missing) { throw "not registered after install: $($missing -join ', ')" }
$unknown = @($ours.DisplayName | Where-Object { $_ -notin $names })
if ($unknown) { throw "registered under another name: $($unknown -join ', ')" }
$office = @($ours | Where-Object DisplayName -eq 'Koja Office')
if ($office.Count -ne 1 -or $office[0].DisplayVersion -notlike "$env:VERSION*") { throw "Koja Office should be there once as ${env:VERSION}: $(($office | ForEach-Object DisplayVersion) -join ', ')" }
# Each MSI once: a second version of the same name means an update left the old one behind.
$twice = @($ours | Where-Object WindowsInstaller -eq 1 | Group-Object DisplayName | Where-Object Count -gt 1 | ForEach-Object Name)
if ($twice) { throw "installed twice: $($twice -join ', ')" }
Write-Output "shown in Windows Settings: $(($ours | Where-Object { -not $_.SystemComponent } | ForEach-Object DisplayName) -join ', ')"

$unsigned = @(); $count = 0
foreach ($p in $packages) {
  $dir = @((Join-Path $env:ProgramFiles $p.Folder), (Join-Path $env:LOCALAPPDATA "Programs\$($p.Folder)")) | Where-Object { Test-Path $_ } | Select-Object -First 1
  if (-not $dir) { throw "$($p.Name): no folder $($p.Folder)" }
  $pe = @(Get-ChildItem $dir -Recurse -File -Include *.exe, *.dll)
  if ("$($p.Stem).exe" -notin $pe.Name) { throw "$($p.Name): no $($p.Stem).exe in $dir" }
  $count += $pe.Count
  $unsigned += @($pe | Where-Object { (Get-AuthenticodeSignature $_.FullName).Status -ne 'Valid' } | ForEach-Object FullName)
}
Write-Output "$count exe/dll files installed, $($unsigned.Count) not validly signed"
$unsigned | ForEach-Object { Write-Output "  unsigned: $_" }
if ($unsigned) {
  if ($env:STRICT -eq '1') { throw 'the Store requires every installed exe/dll to be signed' }
  Write-Output '::warning::some installed exe/dll files are not signed (the Store requires signatures)'
}
Write-Output 'install: ok'

# Compiles assets\openicue.rc (icon and version info) into assets\openicue.res,
# which the window, the engine and Setup link. Run it after editing the .rc.
$ErrorActionPreference = 'Stop'
$assets = Join-Path (Split-Path $PSScriptRoot -Parent) 'assets'
$rc = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\rc.exe" | Sort-Object FullName | Select-Object -Last 1
if (-not $rc) { throw 'rc.exe (Windows SDK) not found' }
Push-Location $assets
try { & $rc.FullName /nologo /fo openicue.res openicue.rc } finally { Pop-Location }
if ($LASTEXITCODE -ne 0) { exit 1 }
Get-Item (Join-Path $assets 'openicue.res') | Select-Object Name, Length

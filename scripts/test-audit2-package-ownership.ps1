$ErrorActionPreference = 'Stop'
$root = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$evidence = Join-Path $root ("artifacts\audit2-package-guard\{0}" -f [Guid]::NewGuid().ToString('N'))
$script:processCalls = 0
$existing = [pscustomobject]@{
    DisplayName = 'MDI Cleaner'
    DisplayVersion = '2.1.0-alpha.7'
    PSPath = 'mock-existing-registry-key'
    InstallLocation = 'C:\ExistingUserInstall'
    UninstallString = 'C:\ExistingUserInstall\uninstall.exe'
}
# 실제 registry와 installer를 접근하지 않고 production script의 거부/finally 흐름을 실행한다.
function Get-ChildItem { param($Path, $ErrorAction); $existing }
function Get-ItemProperty { param([Parameter(ValueFromPipeline)]$InputObject); process { $InputObject } }
function Start-Process { $script:processCalls++; throw 'UNEXPECTED_PROCESS_CALL' }
$caught = ''
try {
    & (Join-Path $PSScriptRoot 'test-package-smoke.ps1') -PortablePath 'output/MDI_Cleaner_Portable.exe' -InstallerPath 'output/MDI_Cleaner_x64-setup.exe' -EvidenceDir $evidence
} catch { $caught = $_.Exception.Message }
$result = Get-Content (Join-Path $evidence 'result.json') -Raw -Encoding utf8 | ConvertFrom-Json
if ($caught -notmatch 'Pre-existing' -or $script:processCalls -ne 0 -or $result.installAttempted) { throw 'Existing-install preservation failed' }
[pscustomobject]@{ passed = $true; processCalls = $script:processCalls; existingEntryPreserved = ($existing.PSPath -eq 'mock-existing-registry-key'); error = $caught; evidence = $evidence } | ConvertTo-Json

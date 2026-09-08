param([ValidateSet('success','nonzero','missing','pre-registry')][string]$Scenario = 'nonzero')
$ErrorActionPreference = 'Stop'
$root = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$evidence = Join-Path $root ("artifacts\r16-package\{0}-{1}" -f $Scenario,[Guid]::NewGuid().ToString('N'))
$mock = [pscustomobject]@{phase='before'; owned=''; uninstallCalls=0}
$fixtureHash = 'A' * 64
function Get-Command { param($Name,$ErrorAction); return $null }
function Start-Sleep { param($Milliseconds); Microsoft.PowerShell.Utility\Start-Sleep -Milliseconds 5 }
function Stop-Process { param($Id,[switch]$Force); }
function Get-ChildItem {
    param($Path,$ErrorAction)
    if ($mock.phase -eq 'installed') { [pscustomobject]@{DisplayName='MDI Cleaner'; DisplayVersion='2.1.0-alpha.7'; PSPath='mock-owned-key'; InstallLocation=$mock.owned; UninstallString=(Join-Path $mock.owned 'uninstall.exe')} }
}
function Get-ItemProperty { param([Parameter(ValueFromPipeline)]$InputObject); process {$InputObject} }
function Get-Item { param($LiteralPath); [pscustomobject]@{Length=10; VersionInfo=[pscustomobject]@{ProductVersion='2.1.0-alpha.7'}} }
function Get-FileHash { param($LiteralPath,$Algorithm); [pscustomobject]@{Hash=$fixtureHash} }
function Test-Path {
    param($LiteralPath,$PathType)
    if ($LiteralPath -like '*output*') { return $true }
    if ($LiteralPath -eq $mock.owned) { return $mock.phase -in @('installed','partial') }
    if ($LiteralPath -like '*uninstall.exe') { return $Scenario -ne 'missing' }
    if ($LiteralPath -like '*mdi-cleaner-backend.exe') { return $mock.phase -eq 'installed' }
    return $false
}
function Start-Process {
    param($FilePath,$ArgumentList,[switch]$PassThru,[switch]$Wait)
    if ($FilePath -like '*setup.exe') {
        $mock.owned = (@($ArgumentList)|Where-Object{$_ -like '/D=*'}).Substring(3)
        $mock.phase = if ($Scenario -eq 'pre-registry') {'partial'} else {'installed'}
        return [pscustomobject]@{ExitCode=0}
    }
    if ($FilePath -like '*uninstall.exe') {
        $mock.uninstallCalls++
        $mock.phase = 'removed'
        return [pscustomobject]@{ExitCode=if($Scenario -eq 'nonzero'){1}else{0}}
    }
    $process = [pscustomobject]@{HasExited=$false; MainWindowHandle=1; Id=123}
    $process|Add-Member ScriptMethod Refresh {}
    $process|Add-Member ScriptMethod WaitForExit {}
    return $process
}
$caught = ''
try { & (Join-Path $PSScriptRoot 'test-package-smoke.ps1') -PortablePath output/MDI_Cleaner_Portable.exe -InstallerPath output/MDI_Cleaner_x64-setup.exe -EvidenceDir $evidence }
catch {$caught=$_.Exception.Message}
$result=Get-Content (Join-Path $evidence 'result.json') -Raw -Encoding utf8|ConvertFrom-Json
switch($Scenario) {
    'success' { if($caught -or $result.status -ne 'passed' -or $result.uninstallExitCode -ne 0){throw 'Positive control failed'} }
    'nonzero' { if($caught -notmatch 'PACKAGE_UNINSTALL_FAILED: 1' -or $result.status -ne 'failed' -or $mock.uninstallCalls -ne 1 -or -not $result.registryRemoved -or -not $result.installDirectoryRemoved){throw 'Nonzero uninstall was not rejected'} }
    'missing' { if($result.uninstallError -ne 'PACKAGE_UNINSTALL_NOT_RUN' -or $result.installDirectoryRemoved -or -not $caught){throw 'Missing uninstaller was not rejected'} }
    'pre-registry' { if($result.installDirectoryRemoved -or -not $caught -or $mock.uninstallCalls -ne 0){throw 'Pre-registry partial install was not preserved as failure'} }
}
[pscustomobject]@{scenario=$Scenario; passed=$true; error=$caught; uninstallCalls=$mock.uninstallCalls; evidence=$evidence}|ConvertTo-Json

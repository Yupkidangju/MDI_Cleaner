param(
    [string]$EvidenceDir = "artifacts\release-r14",
    [string]$RunId = ("release-{0}" -f [DateTimeOffset]::Now.ToString('yyyyMMdd-HHmmss-fff')),
    [DateTimeOffset]$ApprovalExpiresAt = [DateTimeOffset]::Parse('2026-08-31T23:59:59+09:00')
)

$ErrorActionPreference = 'Stop'
$ProjectRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$EvidenceRoot = [IO.Path]::GetFullPath((Join-Path $ProjectRoot $EvidenceDir))
$Evidence = Join-Path $EvidenceRoot $RunId
$Portable = Join-Path $ProjectRoot 'output\MDI_Cleaner_Portable.exe'
$Installer = Join-Path $ProjectRoot 'output\MDI_Cleaner_x64-setup.exe'
$timer = [Diagnostics.Stopwatch]::StartNew()
$result = [ordered]@{
    runId = $RunId
    status = 'running'
    approvalExpiresAt = $ApprovalExpiresAt.ToString('o')
    startedAt = [DateTimeOffset]::Now.ToString('o')
}

function Write-Result {
    $result.durationMs = $timer.ElapsedMilliseconds
    [IO.Directory]::CreateDirectory($Evidence) | Out-Null
    $result | ConvertTo-Json -Depth 8 | Out-File -LiteralPath (Join-Path $Evidence 'result.json') -Encoding utf8
    $result | ConvertTo-Json -Depth 8 | Out-File -LiteralPath (Join-Path $EvidenceRoot 'latest.json') -Encoding utf8
}

try {
    [IO.Directory]::CreateDirectory($Evidence) | Out-Null
    $worktree = & (Join-Path $PSScriptRoot 'get-worktree-evidence-hash.ps1') | ConvertFrom-Json
    $result.worktreeEvidence = $worktree
    $result.mainRsSha256 = (Get-FileHash -LiteralPath (Join-Path $ProjectRoot 'src-tauri\src\main.rs') -Algorithm SHA256).Hash
    $result.buildStartedAt = [DateTimeOffset]::Now.ToString('o')
    if ([DateTimeOffset]::Now -gt $ApprovalExpiresAt) { throw 'VERIFIED_DELETE_APPROVAL_EXPIRED_BEFORE_BUILD' }
    Write-Result

    & (Join-Path $ProjectRoot 'build.ps1') -Type all *>&1 | Tee-Object -FilePath (Join-Path $Evidence 'build.log')
    if (-not (Test-Path -LiteralPath $Portable -PathType Leaf) -or -not (Test-Path -LiteralPath $Installer -PathType Leaf)) { throw 'R14 release artifacts missing after build' }
    $portableItem = Get-Item -LiteralPath $Portable
    $installerItem = Get-Item -LiteralPath $Installer
    $portableCreatedAt = [DateTimeOffset]$portableItem.LastWriteTime
    $installerCreatedAt = [DateTimeOffset]$installerItem.LastWriteTime
    $buildStarted = [DateTimeOffset]::Parse($result.buildStartedAt)
    $approvalValidAtArtifactCreation = $portableCreatedAt -ge $buildStarted -and $installerCreatedAt -ge $buildStarted -and $portableCreatedAt -le $ApprovalExpiresAt -and $installerCreatedAt -le $ApprovalExpiresAt
    if (-not $approvalValidAtArtifactCreation) { throw 'RELEASE_ARTIFACT_OUTSIDE_APPROVAL_WINDOW' }
    $result.buildCompletedAt = [DateTimeOffset]::Now.ToString('o')
    $result.buildLogSha256 = (Get-FileHash -LiteralPath (Join-Path $Evidence 'build.log') -Algorithm SHA256).Hash
    $result.portable = [ordered]@{ path = $Portable; size = $portableItem.Length; createdAt = $portableCreatedAt.ToString('o'); sha256 = (Get-FileHash -LiteralPath $Portable -Algorithm SHA256).Hash }
    $result.installer = [ordered]@{ path = $Installer; size = $installerItem.Length; createdAt = $installerCreatedAt.ToString('o'); sha256 = (Get-FileHash -LiteralPath $Installer -Algorithm SHA256).Hash }
    $result.approvalValidAtArtifactCreation = $approvalValidAtArtifactCreation
    Write-Result

    $positiveEvidence = Join-Path $Evidence 'package-smoke-positive'
    & (Join-Path $PSScriptRoot 'test-package-smoke.ps1') -PortablePath $Portable -InstallerPath $Installer -EvidenceDir $positiveEvidence
    $positive = Get-Content -LiteralPath (Join-Path $positiveEvidence 'result.json') -Raw -Encoding utf8 | ConvertFrom-Json
    if ($positive.status -ne 'passed' -or $positive.uninstallExitCode -ne 0 -or $positive.uninstallError -or -not $positive.portableStarted -or -not $positive.installedStarted -or -not $positive.registryRemoved -or -not $positive.installDirectoryRemoved -or -not $positive.installedExeSha256 -or $positive.installedExeSize -ne $positive.portableSize) {
        throw 'R14 positive package smoke invalid'
    }
    $result.positiveSmoke = $positive
    Write-Result

    $failureEvidence = Join-Path $Evidence 'package-smoke-injected-failure'
    $injectedFailureThrown = $false
    try {
        & (Join-Path $PSScriptRoot 'test-package-smoke.ps1') -PortablePath $Portable -InstallerPath $Installer -EvidenceDir $failureEvidence -InjectFailureAfterInstall
    } catch {
        if ($_.Exception.Message -ne 'INJECTED_PACKAGE_FAILURE') { throw }
        $injectedFailureThrown = $true
    }
    $injected = Get-Content -LiteralPath (Join-Path $failureEvidence 'result.json') -Raw -Encoding utf8 | ConvertFrom-Json
    if (-not $injectedFailureThrown -or -not $injected.expectedFailureObserved -or $injected.uninstallExitCode -ne 0 -or $injected.uninstallError -or -not $injected.registryRemoved -or -not $injected.installDirectoryRemoved) {
        throw 'R14 injected-failure package cleanup invalid'
    }
    $result.injectedFailureSmoke = $injected
    $result.status = 'passed'
    $result.completedAt = [DateTimeOffset]::Now.ToString('o')
    Write-Result
} catch {
    $result.status = 'failed'
    $result.error = $_.Exception.Message
    $result.completedAt = [DateTimeOffset]::Now.ToString('o')
    Write-Result
    throw
} finally {
    $timer.Stop()
}

$result | ConvertTo-Json -Compress -Depth 8

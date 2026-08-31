param(
    [string]$AppPath = "src-tauri\target\debug\mdi-cleaner-backend.exe",
    [string]$EvidenceDir = "artifacts\tauri-e2e-r9"
)

$ErrorActionPreference = "Stop"
$ProjectRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot ".."))
$App = [IO.Path]::GetFullPath((Join-Path $ProjectRoot $AppPath))
$SessionId = "session-{0}" -f [DateTimeOffset]::Now.ToString('yyyyMMdd-HHmmss-fff')
$EvidenceRoot = [IO.Path]::GetFullPath((Join-Path $ProjectRoot $EvidenceDir))
$SessionDir = Join-Path $EvidenceRoot $SessionId
[IO.Directory]::CreateDirectory($SessionDir) | Out-Null
$AppHash = (Get-FileHash -LiteralPath $App -Algorithm SHA256).Hash
$Runs = @()

for ($index = 1; $index -le 3; $index++) {
    $runId = "pass-$index"
    & (Join-Path $PSScriptRoot "test-r8-lifecycle-e2e.ps1") -AppPath $AppPath -EvidenceDir "$EvidenceDir\$SessionId" -RunId $runId
    $resultPath = Join-Path $SessionDir "$runId\result.json"
    $result = Get-Content -LiteralPath $resultPath -Raw -Encoding utf8 | ConvertFrom-Json
    if ($result.status -ne 'passed' -or $result.appSha256 -ne $AppHash -or -not $result.concurrentClose.passed -or $result.concurrentClose.tabCount -ne 1 -or $result.concurrentClose.lifecycleState -notmatch '^count=1;active=.+;valid=(True|true);reserved=0;reservedIds=;committedIds=.+;hydrated=(True|true)$') {
        throw "Lifecycle pass run invalid: $runId"
    }
    $Runs += $result
}

$negativeId = "cancel-failure"
$negativeExit = 0
try {
    & (Join-Path $PSScriptRoot "test-r8-lifecycle-e2e.ps1") -AppPath $AppPath -EvidenceDir "$EvidenceDir\$SessionId" -RunId $negativeId -InjectCancelFailure
} catch {
    $negativeExit = 1
}
$negative = Get-Content -LiteralPath (Join-Path $SessionDir "$negativeId\result.json") -Raw -Encoding utf8 | ConvertFrom-Json
if ($negativeExit -eq 0 -or $negative.status -ne 'failed' -or -not $negative.expectedFailureObserved -or $negative.appSha256 -ne $AppHash) {
    throw "Cancel failure injection did not produce a fresh non-zero artifact"
}

$summary = [pscustomobject]@{
    sessionId = $SessionId
    appSha256 = $AppHash
    consecutivePasses = $Runs.Count
    concurrentCloseBarrier = @{ passes = @($Runs | ForEach-Object { $_.concurrentClose.passed }); inputs = @('mouse-x', 'tab-delete', 'uia-programmatic-invoke'); minimumTabCount = 1; activeTabValid = $true }
    cancelFailureInjection = @{ nonZero = $true; expectedFailureObserved = $true }
    runIds = @($Runs.runId) + $negative.runId
    completedAt = [DateTimeOffset]::Now.ToString('o')
}
$summary | ConvertTo-Json -Depth 4 | Out-File -LiteralPath (Join-Path $SessionDir "summary.json") -Encoding utf8
$summary | ConvertTo-Json -Depth 4 | Out-File -LiteralPath (Join-Path $EvidenceRoot "latest.json") -Encoding utf8
$summary | ConvertTo-Json -Compress

param(
    [string]$AppPath = "src-tauri\target\debug\mdi-cleaner-backend.exe",
    [string]$EvidenceDir = "artifacts\tauri-e2e-r11",
    [int]$SessionCount = 3,
    [int]$PassCount = 3
)

$ErrorActionPreference = 'Stop'
$ProjectRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$App = [IO.Path]::GetFullPath((Join-Path $ProjectRoot $AppPath))
$EvidenceRoot = [IO.Path]::GetFullPath((Join-Path $ProjectRoot $EvidenceDir))
$BatchId = "batch-{0}" -f [DateTimeOffset]::Now.ToString('yyyyMMdd-HHmmss-fff')
$BatchDir = Join-Path $EvidenceRoot $BatchId
$AppHash = (Get-FileHash -LiteralPath $App -Algorithm SHA256).Hash
$BatchStopwatch = [Diagnostics.Stopwatch]::StartNew()
$Sessions = @()
[IO.Directory]::CreateDirectory($BatchDir) | Out-Null
if ($SessionCount -lt 1 -or $PassCount -lt 1) { throw 'SessionCount and PassCount must be positive' }

for ($sessionIndex = 1; $sessionIndex -le $SessionCount; $sessionIndex++) {
    $sessionId = "session-$sessionIndex"
    $sessionStopwatch = [Diagnostics.Stopwatch]::StartNew()
    $runs = @()
    for ($passIndex = 1; $passIndex -le $PassCount; $passIndex++) {
        $runId = "pass-$passIndex"
        & (Join-Path $PSScriptRoot 'test-r8-lifecycle-e2e.ps1') -AppPath $AppPath -EvidenceDir "$EvidenceDir\$BatchId\$sessionId" -RunId $runId -ConcurrentOnly
        $resultPath = Join-Path $BatchDir "$sessionId\$runId\result.json"
        $result = Get-Content -LiteralPath $resultPath -Raw -Encoding utf8 | ConvertFrom-Json
        $inputs = @($result.concurrentClose.inputs)
        $tabAdds = @($result.concurrentClose.tabAddConvergence)
        $tabAddsConverged = $tabAdds.Count -eq 3 -and @($tabAdds | Where-Object { -not $_.passed -or $_.error -or $_.expectedCount -ne $_.appCount -or $_.expectedCount -ne $_.uiaCount -or $_.selectedTabId -ne $_.activeTabId }).Count -eq 0
        $inputAccepted = $inputs.Count -eq 3 -and @($inputs | Where-Object { -not $_.requested -or -not $_.accepted -or -not $_.reserved -or -not $_.committed -or $_.error }).Count -eq 0
        $deleteFocus = @($inputs | Where-Object { $_.source -eq 'tab-delete' -and $_.focusRequired -and $_.focused }).Count -eq 1
        $focusSources = @($result.focusConvergence.sources)
        $focusConverged = $result.focusConvergence.passed -and $focusSources.Count -eq 4 -and @($focusSources | Where-Object { -not $_.passed -or $_.selectedTabId -ne $_.activeTabId -or $_.focusedAutomationId -ne "mdi-tab-$($_.activeTabId)" -or $_.ledgerLiveSetting -notmatch 'Off|0|NotSupported' }).Count -eq 0
        if ($result.status -ne 'passed' -or $result.appSha256 -ne $AppHash -or -not $result.concurrentClose.passed -or -not $tabAddsConverged -or -not $inputAccepted -or -not $deleteFocus -or -not $focusConverged) {
            throw "R11 concurrent pass invalid: $sessionId/$runId"
        }
        $runs += $result
    }
    $sessionStopwatch.Stop()
    $session = [pscustomobject]@{ sessionId = $sessionId; appSha256 = $AppHash; passes = $runs.Count; runIds = @($runs.runId); durationMs = $sessionStopwatch.ElapsedMilliseconds }
    $session | ConvertTo-Json -Depth 5 | Out-File -LiteralPath (Join-Path $BatchDir "$sessionId\summary.json") -Encoding utf8
    $Sessions += $session
}

$BatchStopwatch.Stop()
$currentHash = (Get-FileHash -LiteralPath $App -Algorithm SHA256).Hash
if ($currentHash -ne $AppHash) { throw 'R11 binary changed during multi-session execution' }
$summary = [pscustomobject]@{ batchId = $BatchId; appSha256 = $AppHash; sessions = $Sessions.Count; passesPerSession = $PassCount; totalPasses = ($Sessions | Measure-Object passes -Sum).Sum; tabAddConvergencesPerPass = 3; focusSourcesPerPass = 4; durationMs = $BatchStopwatch.ElapsedMilliseconds; sessionSummaries = @($Sessions.sessionId | ForEach-Object { "$($_)/summary.json" }); completedAt = [DateTimeOffset]::Now.ToString('o') }
$summary | ConvertTo-Json -Depth 6 | Out-File -LiteralPath (Join-Path $BatchDir 'summary.json') -Encoding utf8
$summary | ConvertTo-Json -Depth 6 | Out-File -LiteralPath (Join-Path $EvidenceRoot 'latest.json') -Encoding utf8
$summary | ConvertTo-Json -Compress

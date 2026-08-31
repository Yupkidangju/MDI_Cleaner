param(
    [string]$AppPath = "src-tauri\target\debug\mdi-cleaner-backend.exe",
    [string]$EvidenceDir = "artifacts\tauri-e2e-r14",
    [int]$BatchCount = 3,
    [int]$SessionCount = 3,
    [int]$PassCount = 3,
    [string]$RunId = ("multibatch-{0}" -f [DateTimeOffset]::Now.ToString('yyyyMMdd-HHmmss-fff'))
)

$ErrorActionPreference = 'Stop'
$ProjectRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$App = [IO.Path]::GetFullPath((Join-Path $ProjectRoot $AppPath))
$EvidenceRoot = [IO.Path]::GetFullPath((Join-Path $ProjectRoot $EvidenceDir))
$RunDir = Join-Path $EvidenceRoot $RunId
$AppHash = if (Test-Path -LiteralPath $App -PathType Leaf) { (Get-FileHash -LiteralPath $App -Algorithm SHA256).Hash } else { '' }
$timer = [Diagnostics.Stopwatch]::StartNew()
$batchArtifacts = [Collections.ArrayList]::new()
$result = [ordered]@{
    runId = $RunId
    status = 'running'
    attempt = 1
    retryCount = 0
    appSha256 = $AppHash
    requestedBatches = $BatchCount
    sessionsPerBatch = $SessionCount
    passesPerSession = $PassCount
    completedBatches = 0
    totalPasses = 0
    batches = $batchArtifacts
    startedAt = [DateTimeOffset]::Now.ToString('o')
}

function Write-Result {
    $result.durationMs = $timer.ElapsedMilliseconds
    [IO.Directory]::CreateDirectory($RunDir) | Out-Null
    $result | ConvertTo-Json -Depth 8 | Out-File -LiteralPath (Join-Path $RunDir 'summary.json') -Encoding utf8
    $result | ConvertTo-Json -Depth 8 | Out-File -LiteralPath (Join-Path $EvidenceRoot 'latest.json') -Encoding utf8
}

try {
    if ($BatchCount -lt 1 -or $SessionCount -lt 1 -or $PassCount -lt 1) { throw 'BatchCount, SessionCount and PassCount must be positive' }
    if (-not (Test-Path -LiteralPath $App -PathType Leaf)) { throw "Debug Tauri app missing: $App" }
    [IO.Directory]::CreateDirectory($RunDir) | Out-Null
    Write-Result
    for ($batchIndex = 1; $batchIndex -le $BatchCount; $batchIndex++) {
        $childEvidence = "$EvidenceDir\$RunId\batch-$batchIndex"
        & (Join-Path $PSScriptRoot 'test-r11-concurrent-e2e.ps1') -AppPath $AppPath -EvidenceDir $childEvidence -SessionCount $SessionCount -PassCount $PassCount
        $childRoot = Join-Path $ProjectRoot $childEvidence
        $childLatestPath = Join-Path $childRoot 'latest.json'
        $child = Get-Content -LiteralPath $childLatestPath -Raw -Encoding utf8 | ConvertFrom-Json
        $expectedPasses = $SessionCount * $PassCount
        if ($child.appSha256 -ne $AppHash -or $child.sessions -ne $SessionCount -or $child.passesPerSession -ne $PassCount -or $child.totalPasses -ne $expectedPasses -or $child.tabAddConvergencesPerPass -ne 3) {
            throw "R14 independent batch invalid: batch-$batchIndex"
        }
        $null = $batchArtifacts.Add([pscustomobject]@{
            batchIndex = $batchIndex
            batchId = $child.batchId
            appSha256 = $child.appSha256
            totalPasses = $child.totalPasses
            durationMs = $child.durationMs
            summaryPath = "$childEvidence\$($child.batchId)\summary.json"
            summarySha256 = (Get-FileHash -LiteralPath (Join-Path $childRoot "$($child.batchId)\summary.json") -Algorithm SHA256).Hash
        })
        $result.completedBatches = $batchArtifacts.Count
        $result.totalPasses = ($batchArtifacts | Measure-Object totalPasses -Sum).Sum
        Write-Result
    }
    if ((Get-FileHash -LiteralPath $App -Algorithm SHA256).Hash -ne $AppHash) { throw 'R14 binary changed during independent multi-batch execution' }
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

param(
    [int]$Iterations = 100,
    [int]$Parallelism = 4,
    [string]$EvidenceDir = "artifacts\rust-grant-r11"
)

$ErrorActionPreference = 'Stop'
$ProjectRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$Manifest = Join-Path $ProjectRoot 'src-tauri\Cargo.toml'
$EvidenceRoot = [IO.Path]::GetFullPath((Join-Path $ProjectRoot $EvidenceDir))
$RunId = "run-{0}" -f [DateTimeOffset]::Now.ToString('yyyyMMdd-HHmmss-fff')
$RunDir = Join-Path $EvidenceRoot $RunId
$Stopwatch = [Diagnostics.Stopwatch]::StartNew()
$Result = [ordered]@{ runId = $RunId; status = 'running'; iterations = $Iterations; parallelism = $Parallelism; startedAt = [DateTimeOffset]::Now.ToString('o') }
[IO.Directory]::CreateDirectory($RunDir) | Out-Null

function Write-Result {
    $Result.durationMs = $Stopwatch.ElapsedMilliseconds
    $Result | ConvertTo-Json -Depth 7 | Out-File -LiteralPath (Join-Path $RunDir 'result.json') -Encoding utf8
    $Result | ConvertTo-Json -Depth 7 | Out-File -LiteralPath (Join-Path $EvidenceRoot 'latest.json') -Encoding utf8
}

try {
    if ($Iterations -lt 1 -or $Parallelism -lt 1) { throw 'Iterations and Parallelism must be positive' }
    Write-Result
    $buildOutput = @(& cargo test --manifest-path $Manifest --no-run --message-format=json 2>&1)
    if ($LASTEXITCODE -ne 0) { throw "Rust test binary build failed: $($buildOutput -join [Environment]::NewLine)" }
    $artifacts = @($buildOutput | ForEach-Object {
        try { $_ | ConvertFrom-Json -ErrorAction Stop } catch { $null }
    } | Where-Object { $_.reason -eq 'compiler-artifact' -and $_.profile.test -and $_.target.name -eq 'mdi-cleaner-backend' -and $_.executable })
    $TestExecutable = [IO.Path]::GetFullPath($artifacts[-1].executable)
    if (-not (Test-Path -LiteralPath $TestExecutable -PathType Leaf)) { throw 'Rust test executable missing' }
    $TestHash = (Get-FileHash -LiteralPath $TestExecutable -Algorithm SHA256).Hash

    $runs = @(1..$Iterations | ForEach-Object -Parallel {
        $iteration = $_
        $executable = $using:TestExecutable
        $timer = [Diagnostics.Stopwatch]::StartNew()
        $output = @(& $executable 'grant_high_risk' '--test-threads=8' '--quiet' 2>&1)
        $exitCode = $LASTEXITCODE
        $timer.Stop()
        [pscustomobject]@{ iteration = $iteration; exitCode = $exitCode; durationMs = $timer.ElapsedMilliseconds; error = if ($exitCode -eq 0) { '' } else { $output -join [Environment]::NewLine } }
    } -ThrottleLimit $Parallelism | Sort-Object iteration)
    $failures = @($runs | Where-Object { $_.exitCode -ne 0 })
    $Result.status = if ($failures.Count -eq 0) { 'passed' } else { 'failed' }
    $Result.testExecutable = $TestExecutable
    $Result.testExecutableSha256 = $TestHash
    $Result.firstAttemptPassed = $runs[0].exitCode -eq 0
    $Result.completedIterations = $runs.Count
    $Result.totalTestExecutions = $runs.Count * 8
    $Result.minIterationMs = ($runs | Measure-Object durationMs -Minimum).Minimum
    $Result.maxIterationMs = ($runs | Measure-Object durationMs -Maximum).Maximum
    $Result.meanIterationMs = [Math]::Round(($runs | Measure-Object durationMs -Average).Average, 2)
    $Result.failures = $failures
    $Result.completedAt = [DateTimeOffset]::Now.ToString('o')
    Write-Result
    if ($failures.Count -gt 0) { throw "Rust grant stability failed: $($failures.Count)/$Iterations" }
}
catch {
    $Result.status = 'failed'
    $Result.error = $_.Exception.Message
    $Result.completedAt = [DateTimeOffset]::Now.ToString('o')
    Write-Result
    throw
}

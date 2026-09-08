param([string]$EvidenceDir = 'artifacts/audit2-gates')
$ErrorActionPreference = 'Stop'
$root = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$runId = [DateTimeOffset]::Now.ToString('yyyyMMdd-HHmmss-fff')
$relativeEvidence = "$EvidenceDir/$runId"
$evidence = Join-Path $root $relativeEvidence
New-Item -ItemType Directory -Path $evidence | Out-Null
$results = [Collections.Generic.List[object]]::new()
$summary = [ordered]@{ runId = $runId; startedAt = [DateTimeOffset]::Now.ToString('o'); status = 'running'; releaseDecision = 'HOLD'; gates = $results }
$oldLocation = Get-Location

function Invoke-Gate([string]$Name, [string]$Program, [string[]]$GateArguments) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    $log = Join-Path $evidence "$Name.log"
    New-Item -ItemType File -Path $log | Out-Null
    & $Program @GateArguments *>&1 | Tee-Object -FilePath $log
    $code = $LASTEXITCODE
    $results.Add([pscustomobject]@{ name = $Name; exitCode = $code; elapsedMs = $timer.ElapsedMilliseconds; logSha256 = (Get-FileHash -LiteralPath $log -Algorithm SHA256).Hash })
    if ($code -ne 0) { throw "Gate failed: $Name ($code)" }
}

try {
    Set-Location -LiteralPath $root
    $inputs = @(& git ls-files --cached --others --exclude-standard | Where-Object { $_ -match '^(src/|src-tauri/src/|scripts/|tests/)|^(package(-lock)?\.json|src-tauri/Cargo\.(toml|lock))$' } | Sort-Object -Unique)
    $manifest = @($inputs | ForEach-Object { [pscustomobject]@{ path = $_; sha256 = (Get-FileHash -LiteralPath $_ -Algorithm SHA256).Hash } })
    $manifest | ConvertTo-Json | Out-File (Join-Path $evidence 'source-manifest.json') -Encoding utf8
    $summary.sourceManifestSha256 = (Get-FileHash (Join-Path $evidence 'source-manifest.json') -Algorithm SHA256).Hash
    Invoke-Gate 'node' 'npm.cmd' @('test')
    Invoke-Gate 'rust-debug' 'cargo' @('test','--locked','--manifest-path','src-tauri/Cargo.toml','--all-targets')
    Invoke-Gate 'rust-release' 'cargo' @('test','--locked','--release','--manifest-path','src-tauri/Cargo.toml','--all-targets')
    Invoke-Gate 'clippy-debug' 'cargo' @('clippy','--locked','--manifest-path','src-tauri/Cargo.toml','--all-targets','--','-D','warnings')
    Invoke-Gate 'clippy-release' 'cargo' @('clippy','--locked','--release','--manifest-path','src-tauri/Cargo.toml','--all-targets','--','-D','warnings')
    Invoke-Gate 'rustfmt' 'cargo' @('fmt','--manifest-path','src-tauri/Cargo.toml','--','--check')
    Invoke-Gate 'tauri-debug-build' 'npm.cmd' @('run','tauri','--','build','--debug','--no-bundle','--','--locked')
    $summary.debugAppSha256 = (Get-FileHash 'src-tauri/target/debug/mdi-cleaner-backend.exe' -Algorithm SHA256).Hash
    Invoke-Gate 'performance' 'npm.cmd' @('run','test:performance')
    Invoke-Gate 'npm-audit' 'npm.cmd' @('audit','--audit-level=high')
    Invoke-Gate 'package-ownership' 'pwsh' @('-NoProfile','-File','scripts/test-audit2-package-ownership.ps1')
    Invoke-Gate 'lifecycle' 'pwsh' @('-NoProfile','-File','scripts/test-r8-lifecycle-e2e.ps1','-EvidenceDir',"$relativeEvidence/lifecycle")
    foreach ($inputFile in $manifest) {
        if ((Get-FileHash -LiteralPath $inputFile.path -Algorithm SHA256).Hash -ne $inputFile.sha256) { throw "Source changed during gates: $($inputFile.path)" }
    }
    $approved = @{
        'output/MDI_Cleaner_Portable.exe' = '61BD1C54B0F68949180A0B06F0761ECE9D00229BC801542875EBB9F86EF97A04'
        'output/MDI_Cleaner_x64-setup.exe' = '13773BA9E38B8E201F697DB59F1800A73BB1A4F3E9C65AEEF08800EF8BB3A91E'
    }
    foreach ($path in $approved.Keys) { if ((Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash -ne $approved[$path]) { throw "Historical artifact changed: $path" } }
    $summary.historicalArtifactsPreserved = $true
    $summary.status = 'passed'
} catch {
    $summary.status = 'failed'
    $summary.error = $_.Exception.Message
    throw
} finally {
    $summary.completedAt = [DateTimeOffset]::Now.ToString('o')
    $summary | ConvertTo-Json -Depth 8 | Out-File (Join-Path $evidence 'result.json') -Encoding utf8
    Set-Location -LiteralPath $oldLocation
}

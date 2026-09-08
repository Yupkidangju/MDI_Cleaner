param([string]$EvidenceDir = 'artifacts/dependency-audit')
$ErrorActionPreference = 'Stop'
$root = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$run = Join-Path $root (Join-Path $EvidenceDir ([DateTimeOffset]::Now.ToString('yyyyMMdd-HHmmss-fff')))
New-Item -ItemType Directory -Path $run | Out-Null
& cargo audit --file (Join-Path $root 'src-tauri/Cargo.lock') --json --target-arch x86_64 --target-os windows | Out-File (Join-Path $run 'audit.json') -Encoding utf8
$auditExit = $LASTEXITCODE
foreach ($crate in @('rand@0.7.3', 'rand@0.8.5', 'fxhash', 'unic-ucd-ident')) {
    & cargo tree --locked --manifest-path (Join-Path $root 'src-tauri/Cargo.toml') --target x86_64-pc-windows-msvc --invert $crate | Out-File (Join-Path $run ($crate.Replace('@','-') + '.txt')) -Encoding utf8
    if ($LASTEXITCODE -ne 0) { throw "Reverse tree failed: $crate" }
}
$audit = Get-Content (Join-Path $run 'audit.json') -Raw -Encoding utf8 | ConvertFrom-Json
[pscustomobject]@{ completedAt = [DateTimeOffset]::Now.ToString('o'); auditExit = $auditExit; database = $audit.database; vulnerabilities = $audit.vulnerabilities.count; warnings = $audit.warnings; lockSha256 = (Get-FileHash (Join-Path $root 'src-tauri/Cargo.lock') -Algorithm SHA256).Hash } | ConvertTo-Json -Depth 20 | Out-File (Join-Path $run 'summary.json') -Encoding utf8
if ($auditExit -ne 0) { throw 'Dependency audit failed; see preserved JSON' }

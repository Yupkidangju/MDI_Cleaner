param([string]$OutputPath = "")

$ErrorActionPreference = "Stop"
$ProjectRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot ".."))
$files = @(& git -C $ProjectRoot ls-files --cached --others --exclude-standard) |
    Where-Object { $_ -notmatch '^(node_modules|dist|output|src-tauri/target|artifacts)/' -and $_ -ne 'docs/multi_audit/1/re_audit_execution_log_1.md' } |
    Sort-Object
$manifest = foreach ($relative in $files) {
    $absolute = Join-Path $ProjectRoot $relative
    if (Test-Path -LiteralPath $absolute -PathType Leaf) {
        "$relative`0$((Get-FileHash -LiteralPath $absolute -Algorithm SHA256).Hash)"
    }
}
$normalized = $manifest -join "`n"
$hash = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($normalized)))
$result = [pscustomobject]@{
    method = "sorted git ls-files cached+others, excluding generated dirs and self-referential execution log, per-file SHA-256 manifest, LF joined, UTF-8 SHA-256"
    sha256 = $hash
    entries = $manifest.Count
    generatedAt = [DateTimeOffset]::Now.ToString('o')
}
if ($OutputPath) {
    $resolved = [IO.Path]::GetFullPath((Join-Path $ProjectRoot $OutputPath))
    [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($resolved)) | Out-Null
    $result | ConvertTo-Json | Out-File -LiteralPath $resolved -Encoding utf8
}
$result | ConvertTo-Json -Compress

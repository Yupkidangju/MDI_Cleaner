param (
    [Parameter(Mandatory = $false)]
    [string]$AppPath = "src-tauri\target\debug\mdi-cleaner-backend.exe",

    [Parameter(Mandatory = $false)]
    [string]$EvidenceDir = "artifacts\tauri-e2e"
)

$ErrorActionPreference = "Stop"
$ProjectRoot = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot ".."))
$ResolvedApp = [System.IO.Path]::GetFullPath((Join-Path $ProjectRoot $AppPath))
$ResolvedEvidence = [System.IO.Path]::GetFullPath((Join-Path $ProjectRoot $EvidenceDir))
$RuntimeRoot = [System.IO.Path]::GetFullPath((Join-Path $ProjectRoot ("tests\.runtime\tauri-e2e-{0}" -f $PID)))
$RuntimeParent = [System.IO.Path]::GetFullPath((Join-Path $ProjectRoot "tests\.runtime"))
$PreviousGrant = $env:MDI_E2E_SESSION_ROOTS
$AppProcess = $null

function Invoke-WinApp {
    param([Parameter(ValueFromRemainingArguments = $true)][string[]]$Arguments)
    & winapp @Arguments
    if ($LASTEXITCODE -ne 0) {
        throw "winapp $($Arguments -join ' ') failed with exit code $LASTEXITCODE"
    }
}

function Get-MatchCount {
    param([string]$Selector, [int]$ProcessId)
    $raw = & winapp ui search $Selector -a $ProcessId --json
    if ($LASTEXITCODE -ne 0) { return 0 }
    $result = $raw | ConvertFrom-Json
    return [int]$result.matchCount
}

try {
    if (-not (Get-Command winapp -ErrorAction SilentlyContinue)) {
        throw "winapp CLI is required"
    }
    if (-not (Test-Path -LiteralPath $ResolvedApp -PathType Leaf)) {
        throw "Tauri binary missing: $ResolvedApp"
    }
    if (-not $RuntimeRoot.StartsWith($RuntimeParent + "\", [System.StringComparison]::OrdinalIgnoreCase)) {
        throw "Unsafe runtime fixture path: $RuntimeRoot"
    }

    New-Item -ItemType Directory -Path $RuntimeRoot -Force | Out-Null
    [System.IO.File]::WriteAllText((Join-Path $RuntimeRoot "alpha.txt"), "alpha", [System.Text.UTF8Encoding]::new($false))
    [System.IO.File]::WriteAllText((Join-Path $RuntimeRoot "beta.txt"), "beta", [System.Text.UTF8Encoding]::new($false))
    New-Item -ItemType Directory -Path $ResolvedEvidence -Force | Out-Null
    $env:MDI_E2E_SESSION_ROOTS = $RuntimeRoot

    $AppProcess = Start-Process -FilePath $ResolvedApp -PassThru
    $appPid = $AppProcess.Id
    Invoke-WinApp ui wait-for "New Tab" -a $appPid --timeout 30000

    $fixtureName = Split-Path -Leaf $RuntimeRoot
    Invoke-WinApp ui wait-for $fixtureName -a $appPid --timeout 10000
    Invoke-WinApp ui send-keys "enter" --target $fixtureName -a $appPid
    Invoke-WinApp ui wait-for "alpha.txt" -a $appPid --timeout 10000

    $tabsBefore = Get-MatchCount "mdi-tab-" $appPid
    Invoke-WinApp ui send-keys "ctrl+t" -a $appPid --via send-input
    Start-Sleep -Milliseconds 300
    $tabsAfterAdd = Get-MatchCount "mdi-tab-" $appPid
    if ($tabsAfterAdd -ne $tabsBefore + 1) {
        throw "Ctrl+T tab count mismatch: before=$tabsBefore after=$tabsAfterAdd"
    }
    Invoke-WinApp ui send-keys "ctrl+w" -a $appPid --via send-input
    Start-Sleep -Milliseconds 300
    if ((Get-MatchCount "mdi-tab-" $appPid) -ne $tabsBefore) {
        throw "Ctrl+W did not restore the tab count"
    }

    Invoke-WinApp ui send-keys "alt+d" -a $appPid --via send-input
    Invoke-WinApp ui wait-for "Path" -a $appPid --timeout 3000
    Invoke-WinApp ui send-keys "escape" -a $appPid --via send-input

    Invoke-WinApp ui send-keys "space" --target "alpha.txt" -a $appPid
    Invoke-WinApp ui send-keys "alt+enter" -a $appPid --via send-input
    Invoke-WinApp ui wait-for "prop-title" -a $appPid --timeout 5000
    Invoke-WinApp ui send-keys "escape" -a $appPid --via send-input
    Invoke-WinApp ui wait-for "prop-title" -a $appPid --gone --timeout 5000

    Invoke-WinApp ui send-keys "delete" --target "alpha.txt" -a $appPid
    Invoke-WinApp ui wait-for "dialog-title" -a $appPid --timeout 5000
    Invoke-WinApp ui send-keys "escape" -a $appPid --via send-input
    Invoke-WinApp ui wait-for "dialog-title" -a $appPid --gone --timeout 5000
    if (-not (Test-Path -LiteralPath (Join-Path $RuntimeRoot "alpha.txt") -PathType Leaf)) {
        throw "Delete confirmation cancel changed the fixture"
    }

    Invoke-WinApp ui inspect -a $appPid --depth 8 --json | Out-File -LiteralPath (Join-Path $ResolvedEvidence "accessibility-tree.json") -Encoding utf8
    Invoke-WinApp ui screenshot -a $appPid --output (Join-Path $ResolvedEvidence "tauri-e2e.png")
    [pscustomobject]@{
        processId = $appPid
        tabsBefore = $tabsBefore
        tabsAfterAdd = $tabsAfterAdd
        deleteCancelled = $true
        fixturePreserved = $true
        completedAt = [DateTimeOffset]::Now.ToString("o")
    } | ConvertTo-Json | Out-File -LiteralPath (Join-Path $ResolvedEvidence "result.json") -Encoding utf8
}
finally {
    if ($AppProcess -and -not $AppProcess.HasExited) {
        Stop-Process -Id $AppProcess.Id -Force
        $AppProcess.WaitForExit()
    }
    if ($null -eq $PreviousGrant) { Remove-Item Env:MDI_E2E_SESSION_ROOTS -ErrorAction SilentlyContinue }
    else { $env:MDI_E2E_SESSION_ROOTS = $PreviousGrant }
    if (Test-Path -LiteralPath $RuntimeRoot) {
        $resolved = [System.IO.Path]::GetFullPath($RuntimeRoot)
        if (-not $resolved.StartsWith($RuntimeParent + "\", [System.StringComparison]::OrdinalIgnoreCase)) {
            throw "Unsafe runtime cleanup path: $resolved"
        }
        Remove-Item -LiteralPath $resolved -Recurse -Force
    }
}

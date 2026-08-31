param(
    [string]$ExternalDrive = "D:",
    [string]$EvidenceDir = "artifacts\physical-gates-r13"
)

$ErrorActionPreference = "Stop"
$ProjectRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot ".."))
$RuntimeRoot = [IO.Path]::GetFullPath((Join-Path $ProjectRoot "tests\.runtime"))
$RunId = "run-{0}-{1}" -f [DateTimeOffset]::Now.ToString('yyyyMMdd-HHmmss-fff'), $PID
$EvidenceRoot = [IO.Path]::GetFullPath((Join-Path $ProjectRoot $EvidenceDir))
$RunDir = Join-Path $EvidenceRoot $RunId
$DriveLetter = $ExternalDrive.Trim().TrimEnd(':', '\').ToUpperInvariant()
$UsbBase = [IO.Path]::GetFullPath("${DriveLetter}:\MDI_Cleaner_R13_$RunId")
$LocalBase = [IO.Path]::GetFullPath((Join-Path $RuntimeRoot "r13-physical-$PID"))
$OldUsbRoot = $env:MDI_R13_USB_ROOT
$OldLocalRoot = $env:MDI_R13_LOCAL_ROOT
$Stopwatch = [Diagnostics.Stopwatch]::StartNew()
$Result = [ordered]@{ runId = $RunId; status = "running"; startedAt = [DateTimeOffset]::Now.ToString('o'); externalDrive = "${DriveLetter}:" }
[IO.Directory]::CreateDirectory($RunDir) | Out-Null

function Write-Result {
    $Result.durationMs = $Stopwatch.ElapsedMilliseconds
    $Result | ConvertTo-Json -Depth 8 | Out-File -LiteralPath (Join-Path $RunDir "result.json") -Encoding utf8
    $Result | ConvertTo-Json -Depth 8 | Out-File -LiteralPath (Join-Path $EvidenceRoot "latest.json") -Encoding utf8
}

function Remove-OwnedFixture([string]$Path, [string]$ExpectedParent) {
    $resolved = [IO.Path]::GetFullPath($Path)
    $parent = [IO.Path]::GetFullPath($ExpectedParent).TrimEnd('\') + '\'
    if (-not $resolved.StartsWith($parent, [StringComparison]::OrdinalIgnoreCase)) { throw "Unsafe fixture cleanup path: $resolved" }
    if (Test-Path -LiteralPath $resolved) { [IO.Directory]::Delete($resolved, $true) }
}

try {
    Write-Result
    $volume = Get-Volume -DriveLetter $DriveLetter
    $partition = Get-Partition -DriveLetter $DriveLetter
    $disk = Get-Disk -Number $partition.DiskNumber
    if ([string]$disk.BusType -ne 'USB' -or [string]$volume.DriveType -ne 'Removable' -or $disk.IsBoot -or $disk.IsSystem) {
        throw "R13 physical gate requires non-system USB removable volume"
    }
    if (-not $UsbBase.StartsWith("${DriveLetter}:\MDI_Cleaner_R13_", [StringComparison]::OrdinalIgnoreCase)) { throw "Unsafe USB fixture root" }
    if (-not $LocalBase.StartsWith($RuntimeRoot.TrimEnd('\') + '\', [StringComparison]::OrdinalIgnoreCase)) { throw "Unsafe local fixture root" }

    $serialHash = if ($disk.SerialNumber) { [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($disk.SerialNumber.Trim()))) } else { "" }
    $Result.hardware = [ordered]@{ diskNumber = $disk.Number; friendlyName = $disk.FriendlyName; serialSha256 = $serialHash; busType = [string]$disk.BusType; driveType = [string]$volume.DriveType; fileSystem = $volume.FileSystem; volumePath = $volume.Path; size = [long]$volume.Size; freeBefore = [long]$volume.SizeRemaining }
    [IO.Directory]::CreateDirectory($UsbBase) | Out-Null
    [IO.Directory]::CreateDirectory($LocalBase) | Out-Null
    $env:MDI_R13_USB_ROOT = $UsbBase
    $env:MDI_R13_LOCAL_ROOT = $LocalBase

    $output = @(& cargo test --manifest-path (Join-Path $ProjectRoot "src-tauri\Cargo.toml") --features physical-tests r13_physical -- --test-threads=1 --nocapture 2>&1)
    $testExit = $LASTEXITCODE
    $outputPath = Join-Path $RunDir "test-output.log"
    $output | Out-File -LiteralPath $outputPath -Encoding utf8
    $markers = @()
    foreach ($line in $output) {
        if ([string]$line -match 'R13_JSON:(\{.*\})') { $markers += ($Matches[1] | ConvertFrom-Json) }
    }
    $Result.testExitCode = $testExit
    $Result.testOutputSha256 = (Get-FileHash -LiteralPath $outputPath -Algorithm SHA256).Hash
    $Result.gates = $markers
    $Result.gateCount = $markers.Count
    $Result.allGatesPassed = $markers.Count -eq 3 -and @($markers | Where-Object { -not $_.passed }).Count -eq 0
    if ($testExit -ne 0 -or -not $Result.allGatesPassed) { throw "R13 physical gate failed: exit=$testExit markers=$($markers.Count)" }
    $Result.status = "passed"
}
catch {
    $Result.status = "failed"
    $Result.error = $_.Exception.Message
}
finally {
    if ($null -eq $OldUsbRoot) { Remove-Item Env:MDI_R13_USB_ROOT -ErrorAction SilentlyContinue } else { $env:MDI_R13_USB_ROOT = $OldUsbRoot }
    if ($null -eq $OldLocalRoot) { Remove-Item Env:MDI_R13_LOCAL_ROOT -ErrorAction SilentlyContinue } else { $env:MDI_R13_LOCAL_ROOT = $OldLocalRoot }
    $usbCleanup = $false
    $localCleanup = $false
    try { Remove-OwnedFixture $UsbBase "${DriveLetter}:\"; $usbCleanup = -not (Test-Path -LiteralPath $UsbBase) } catch { $Result.usbCleanupError = $_.Exception.Message }
    try { Remove-OwnedFixture $LocalBase $RuntimeRoot; $localCleanup = -not (Test-Path -LiteralPath $LocalBase) } catch { $Result.localCleanupError = $_.Exception.Message }
    $volumeAfter = Get-Volume -DriveLetter $DriveLetter -ErrorAction SilentlyContinue
    $Result.cleanup = [ordered]@{ usbRemoved = $usbCleanup; localRemoved = $localCleanup; freeAfter = if ($volumeAfter) { [long]$volumeAfter.SizeRemaining } else { 0 } }
    $Result.completedAt = [DateTimeOffset]::Now.ToString('o')
    Write-Result
}

if ($Result.status -ne "passed") { throw $Result.error }
$Result | ConvertTo-Json -Compress -Depth 8

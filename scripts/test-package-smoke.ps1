param (
    [Parameter(Mandatory = $true)][string]$PortablePath,
    [Parameter(Mandatory = $true)][string]$InstallerPath,
    [Parameter(Mandatory = $false)][string]$EvidenceDir = "artifacts\package-smoke",
    [switch]$InjectFailureAfterInstall
)

$ErrorActionPreference = "Stop"
$ProjectRoot = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot ".."))

function Resolve-ProjectPath([string]$Path) {
    if ([System.IO.Path]::IsPathRooted($Path)) { return [System.IO.Path]::GetFullPath($Path) }
    [System.IO.Path]::GetFullPath((Join-Path $ProjectRoot $Path))
}

$Portable = Resolve-ProjectPath $PortablePath
$Installer = Resolve-ProjectPath $InstallerPath
$Evidence = Resolve-ProjectPath $EvidenceDir
$ExpectedVersion = (Get-Content -LiteralPath (Join-Path $ProjectRoot "package.json") -Raw -Encoding utf8 | ConvertFrom-Json).version
$RegistryRoot = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall'
$StartedAt = [DateTimeOffset]::Now.ToString('o')

function Assert-AppStarts {
    param([string]$Executable, [string]$Label)
    $process = Start-Process -FilePath $Executable -PassThru
    try {
        if (Get-Command winapp -ErrorAction SilentlyContinue) {
            & winapp ui wait-for "New Tab" -a $process.Id --timeout 30000
            if ($LASTEXITCODE -ne 0) { throw "$Label UI smoke failed" }
        } else {
            $deadline = [DateTime]::UtcNow.AddSeconds(30)
            do { Start-Sleep -Milliseconds 250; $process.Refresh() } while (-not $process.HasExited -and $process.MainWindowHandle -eq 0 -and [DateTime]::UtcNow -lt $deadline)
            if ($process.HasExited -or $process.MainWindowHandle -eq 0) { throw "$Label window smoke failed" }
        }
    }
    finally {
        if (-not $process.HasExited) {
            Stop-Process -Id $process.Id -Force
            $process.WaitForExit()
        }
    }
}

if (-not (Test-Path -LiteralPath $Portable -PathType Leaf)) { throw "Portable artifact missing: $Portable" }
if (-not (Test-Path -LiteralPath $Installer -PathType Leaf)) { throw "Installer artifact missing: $Installer" }
New-Item -ItemType Directory -Path $Evidence -Force | Out-Null

$failure = $null
$installerProcess = $null
$uninstallProcess = $null
$uninstallKey = $null
$installLocation = ""
$afterIdentity = ""
$installedHash = ""
$installedSize = 0
$portableStarted = $false
$installedStarted = $false
$portableHash = (Get-FileHash -LiteralPath $Portable -Algorithm SHA256).Hash
try {
    Assert-AppStarts $Portable "portable"
    $portableStarted = $true
    $beforeEntries = @(Get-ChildItem $RegistryRoot -ErrorAction SilentlyContinue | Get-ItemProperty | Where-Object { $_.DisplayName -eq 'MDI Cleaner' })
    if ($beforeEntries.Count -ne 0) { throw "Pre-existing MDI Cleaner uninstall entry must be cleaned before package smoke" }
    $installerProcess = Start-Process -FilePath $Installer -ArgumentList "/S" -PassThru -Wait
    if ($installerProcess.ExitCode -ne 0) { throw "NSIS install failed: $($installerProcess.ExitCode)" }
    $uninstallKey = Get-ChildItem $RegistryRoot -ErrorAction SilentlyContinue | Get-ItemProperty |
        Where-Object { $_.DisplayName -eq 'MDI Cleaner' -and $_.DisplayVersion -eq $ExpectedVersion } | Select-Object -First 1
    if (-not $uninstallKey) { throw "Installed MDI Cleaner registry entry missing" }
    $installLocation = ([string]$uninstallKey.InstallLocation).Trim('"')
    $installedExe = Join-Path $installLocation "mdi-cleaner-backend.exe"
    if (-not (Test-Path -LiteralPath $installedExe -PathType Leaf)) { throw "Installed executable missing: $installedExe" }
    $installedHash = (Get-FileHash -LiteralPath $installedExe -Algorithm SHA256).Hash
    $installedItem = Get-Item -LiteralPath $installedExe
    $installedSize = $installedItem.Length
    if ($installedItem.Length -ne (Get-Item -LiteralPath $Portable).Length) { throw "Installed executable size mismatch" }
    if ($installedItem.VersionInfo.ProductVersion -ne $ExpectedVersion) { throw "Installed executable version mismatch" }
    $afterIdentity = "$($uninstallKey.PSPath)|$($uninstallKey.DisplayVersion)|$($uninstallKey.UninstallString)"
    if ($InjectFailureAfterInstall) { throw "INJECTED_PACKAGE_FAILURE" }
    Assert-AppStarts $installedExe "installed NSIS"
    $installedStarted = $true
}
catch { $failure = $_ }
finally {
    $cleanupEntry = Get-ChildItem $RegistryRoot -ErrorAction SilentlyContinue | Get-ItemProperty | Where-Object { $_.DisplayName -eq 'MDI Cleaner' } | Select-Object -First 1
    if ($cleanupEntry) {
        if (-not $installLocation) { $installLocation = ([string]$cleanupEntry.InstallLocation).Trim('"') }
        $uninstaller = ([string]$cleanupEntry.UninstallString).Trim('"')
        if (Test-Path -LiteralPath $uninstaller) { $uninstallProcess = Start-Process -FilePath $uninstaller -ArgumentList "/S" -PassThru -Wait }
    }
    $cleanupDeadline = [DateTime]::UtcNow.AddSeconds(15)
    do {
        Start-Sleep -Milliseconds 250
        $remainingEntry = Get-ChildItem $RegistryRoot -ErrorAction SilentlyContinue | Get-ItemProperty | Where-Object { $_.DisplayName -eq 'MDI Cleaner' }
    } while (($remainingEntry -or ($installLocation -and (Test-Path -LiteralPath $installLocation))) -and [DateTime]::UtcNow -lt $cleanupDeadline)
    $registryRemoved = -not $remainingEntry
    $installDirectoryRemoved = -not $installLocation -or -not (Test-Path -LiteralPath $installLocation)
}

$result = [pscustomobject]@{
    status = if ($failure) { "failed" } else { "passed" }
    expectedFailureObserved = [bool]($InjectFailureAfterInstall -and $failure.Exception.Message -eq 'INJECTED_PACKAGE_FAILURE')
    error = if ($failure) { $failure.Exception.Message } else { "" }
    expectedVersion = $ExpectedVersion
    startedAt = $StartedAt
    registryEntry = $afterIdentity
    portablePath = $Portable
    installerPath = $Installer
    portableSize = (Get-Item -LiteralPath $Portable).Length
    installerSize = (Get-Item -LiteralPath $Installer).Length
    installedExeSize = $installedSize
    portableSha256 = $portableHash
    installerSha256 = (Get-FileHash -LiteralPath $Installer -Algorithm SHA256).Hash
    installedExeSha256 = $installedHash
    installerExitCode = if ($installerProcess) { $installerProcess.ExitCode } else { $null }
    uninstallExitCode = if ($uninstallProcess) { $uninstallProcess.ExitCode } else { $null }
    portableStarted = $portableStarted
    installedStarted = $installedStarted
    registryRemoved = $registryRemoved
    installDirectoryRemoved = $installDirectoryRemoved
    completedAt = [DateTimeOffset]::Now.ToString("o")
}
$result | ConvertTo-Json | Out-File -LiteralPath (Join-Path $Evidence "result.json") -Encoding utf8
if (-not $registryRemoved -or -not $installDirectoryRemoved) { throw "Package cleanup failed" }
if ($failure) { throw $failure }

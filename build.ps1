param (
    [Parameter(Mandatory = $false)]
    [ValidateSet("install", "portable", "all")]
    [string]$Type,

    [Parameter(Mandatory = $false)]
    [switch]$Interactive
)

$ErrorActionPreference = "Stop"
$ProjectRoot = [System.IO.Path]::GetFullPath($PSScriptRoot)
$PreviousLocation = Get-Location
$Package = Get-Content -LiteralPath (Join-Path $ProjectRoot "package.json") -Raw -Encoding utf8 | ConvertFrom-Json
$OutputDir = Join-Path $ProjectRoot "output"
$StageDir = Join-Path $OutputDir (".mdi-build-{0}" -f $PID)
$RawBinary = Join-Path $ProjectRoot "src-tauri\target\release\mdi-cleaner-backend.exe"
$GeneratedInstaller = Join-Path $ProjectRoot ("src-tauri\target\release\bundle\nsis\MDI Cleaner_{0}_x64-setup.exe" -f $Package.version)
$PortableOutput = Join-Path $OutputDir "MDI_Cleaner_Portable.exe"
$InstallerOutput = Join-Path $OutputDir "MDI_Cleaner_x64-setup.exe"

function Write-Header {
    param([string]$Text)
    Write-Host "`n=== $Text ===" -ForegroundColor Cyan
}

function Get-UserChoice {
    Write-Host "`n[Select Build Option]" -ForegroundColor Yellow
    Write-Host "1. Install (NSIS)"
    Write-Host "2. Portable"
    Write-Host "3. All"
    Write-Host "Q. Quit"
    switch (Read-Host "Choice") {
        "1" { "install" }
        "2" { "portable" }
        "3" { "all" }
        "Q" { exit 0 }
        default { $null }
    }
}

function Invoke-Checked {
    param(
        [Parameter(Mandatory = $true)][string]$Command,
        [Parameter(Mandatory = $true)][string[]]$Arguments
    )
    & $Command @Arguments
    if ($LASTEXITCODE -ne 0) {
        throw "$Command failed with exit code $LASTEXITCODE"
    }
}

try {
    Set-Location -LiteralPath $ProjectRoot
    Write-Host "ProjectRoot: $ProjectRoot" -ForegroundColor Gray

    if (-not (Get-Command "npm.cmd" -ErrorAction SilentlyContinue)) { throw "npm.cmd not found" }
    if (-not (Get-Command "cargo.exe" -ErrorAction SilentlyContinue)) { throw "cargo.exe not found" }
    if (-not (Get-Command "npx.cmd" -ErrorAction SilentlyContinue)) { throw "npx.cmd not found" }

    if ($Interactive -or (-not $Type)) {
        while (-not $Type) { $Type = Get-UserChoice }
    }

    New-Item -ItemType Directory -Path $OutputDir -Force | Out-Null
    if (Test-Path -LiteralPath $StageDir) {
        $resolvedStage = [System.IO.Path]::GetFullPath($StageDir)
        if (-not $resolvedStage.StartsWith($OutputDir + "\", [System.StringComparison]::OrdinalIgnoreCase)) {
            throw "Unsafe staging path: $resolvedStage"
        }
        Remove-Item -LiteralPath $resolvedStage -Recurse -Force
    }
    New-Item -ItemType Directory -Path $StageDir | Out-Null

    Write-Header "Installing locked dependencies"
    Invoke-Checked "npm.cmd" @("ci")

    Write-Header "Building Tauri artifacts"
    $tauriArgs = @("tauri", "build", "--ci")
    if ($Type -eq "portable") {
        $tauriArgs += "--no-bundle"
    }
    else {
        $tauriArgs += @("--bundles", "nsis")
    }
    $tauriArgs += @("--", "--locked")
    Invoke-Checked "npx.cmd" $tauriArgs

    if ($Type -in @("portable", "all")) {
        if (-not (Test-Path -LiteralPath $RawBinary -PathType Leaf)) {
            throw "Portable artifact missing: $RawBinary"
        }
        Copy-Item -LiteralPath $RawBinary -Destination (Join-Path $StageDir "MDI_Cleaner_Portable.exe")
    }

    if ($Type -in @("install", "all")) {
        if (-not (Test-Path -LiteralPath $GeneratedInstaller -PathType Leaf)) {
            throw "NSIS artifact missing: $GeneratedInstaller"
        }
        Copy-Item -LiteralPath $GeneratedInstaller -Destination (Join-Path $StageDir "MDI_Cleaner_x64-setup.exe")
    }

    if ($Type -in @("portable", "all")) {
        Copy-Item -LiteralPath (Join-Path $StageDir "MDI_Cleaner_Portable.exe") -Destination $PortableOutput -Force
        if (-not (Test-Path -LiteralPath $PortableOutput -PathType Leaf)) {
            throw "Portable output assertion failed: $PortableOutput"
        }
    }
    if ($Type -in @("install", "all")) {
        Copy-Item -LiteralPath (Join-Path $StageDir "MDI_Cleaner_x64-setup.exe") -Destination $InstallerOutput -Force
        if (-not (Test-Path -LiteralPath $InstallerOutput -PathType Leaf)) {
            throw "Installer output assertion failed: $InstallerOutput"
        }
    }

    Write-Header "Build completed"
    if ($Type -in @("portable", "all")) { Get-Item -LiteralPath $PortableOutput | Select-Object FullName, Length, LastWriteTime }
    if ($Type -in @("install", "all")) { Get-Item -LiteralPath $InstallerOutput | Select-Object FullName, Length, LastWriteTime }
}
finally {
    if (Test-Path -LiteralPath $StageDir) {
        $resolvedStage = [System.IO.Path]::GetFullPath($StageDir)
        if ($resolvedStage.StartsWith($OutputDir + "\", [System.StringComparison]::OrdinalIgnoreCase)) {
            Remove-Item -LiteralPath $resolvedStage -Recurse -Force
        }
    }
    Set-Location -LiteralPath $PreviousLocation
}

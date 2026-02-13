# Massive Data Intelligence Cleaner Build Script
# [v1.0.0] - Full UI/UX refactoring with premium dark theme

param (
    [Parameter(Mandatory = $false)]
    [ValidateSet("install", "portable", "all")]
    [string]$Type,

    [Parameter(Mandatory = $false)]
    [switch]$Interactive
)

$ErrorActionPreference = "Stop"

# Set Script Root
$CurrentDir = Get-Location
$ScriptRoot = $CurrentDir.Path
if (-not $ScriptRoot) { $ScriptRoot = "." }
Write-Host "ScriptRoot: $ScriptRoot" -ForegroundColor Gray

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
    
    $choice = Read-Host "Choice"
    switch ($choice) {
        "1" { return "install" }
        "2" { return "portable" }
        "3" { return "all" }
        "Q" { exit }
        default { return $null }
    }
}

# 1. Environment Check
Write-Header "Checking Environment..."
if (-not (Get-Command "npm" -ErrorAction SilentlyContinue)) { throw "npm not found" }
if (-not (Get-Command "cargo" -ErrorAction SilentlyContinue)) { throw "cargo not found" }

# 2. Interactive Mode
if ($Interactive -or (-not $Type)) {
    while (-not $Type) {
        $Type = Get-UserChoice
    }
}

Write-Header "Build Starting: $Type"

# 3. Prepare Output Directory
$OutputDir = Join-Path -Path $ScriptRoot -ChildPath "output"

# Kill running processes to release file locks
Write-Host "Checking for running processes..." -ForegroundColor Gray
$ProcNames = @("MDI_Cleaner_Portable", "mdi-cleaner-backend", "MDI Cleaner")
foreach ($p in $ProcNames) {
    $found = Get-Process -Name $p -ErrorAction SilentlyContinue
    if ($found) {
        Write-Host "Killing process: $p" -ForegroundColor Yellow
        $found | Stop-Process -Force -ErrorAction SilentlyContinue
        Start-Sleep -Seconds 1
    }
}

if (Test-Path -Path $OutputDir) {
    Write-Host "Cleaning output directory..." -ForegroundColor Gray
    Get-ChildItem -Path "$OutputDir\*" -Recurse | ForEach-Object {
        try {
            Remove-Item -Path $_.FullName -Force -ErrorAction Stop
        }
        catch {
            Write-Warning "Failed to delete: $($_.FullName)"
        }
    }
}
else {
    New-Item -ItemType Directory -Path $OutputDir -Force | Out-Null
}

# 4. Install Dependencies
Write-Header "Installing Dependencies..."
npm install

# 5. Execute Tauri Build
$ReleaseBundleDir = Join-Path -Path $ScriptRoot -ChildPath "src-tauri\target\release\bundle"
$RawBinaryPath = Join-Path -Path $ScriptRoot -ChildPath "src-tauri\target\release\mdi-cleaner-backend.exe"

$TauriArgs = @("tauri", "build")

if ($Type -eq "install") {
    $TauriArgs += "--bundles"
    $TauriArgs += "nsis"
}
elseif ($Type -eq "portable") {
    $TauriArgs += "--bundles"
    $TauriArgs += "nsis"
}

Write-Header "Running Tauri Build (npx tauri build)..."

# Clean old artifacts before build to prevent stale copy
if (Test-Path -Path $RawBinaryPath) {
    Write-Host "Removing old binary: $RawBinaryPath" -ForegroundColor Gray
    Remove-Item -Path $RawBinaryPath -Force -ErrorAction SilentlyContinue
}

npx $TauriArgs

if ($LASTEXITCODE -ne 0) {
    Write-Host "`nError: Tauri build failed with exit code $LASTEXITCODE" -ForegroundColor Red
    exit $LASTEXITCODE
}

# 6. Organize Output
Write-Header "Organizing Output..."

# 6.1 NSIS
$NsisDir = Join-Path -Path $ReleaseBundleDir -ChildPath "nsis"
if (Test-Path -Path $NsisDir) {
    Get-ChildItem -Path $NsisDir -Filter "*.exe" | ForEach-Object {
        Copy-Item -Path $_.FullName -Destination (Join-Path -Path $OutputDir -ChildPath $_.Name) -Force
        Write-Host "Copied NSIS build: $($_.Name)" -ForegroundColor Green
    }
}

# 6.2 Portable
if ($Type -eq "portable" -or $Type -eq "all") {
    if (Test-Path -Path $RawBinaryPath) {
        $PortableName = "MDI_Cleaner_Portable.exe"
        Copy-Item -Path $RawBinaryPath -Destination (Join-Path -Path $OutputDir -ChildPath $PortableName) -Force
        Write-Host "Copied Portable build: $PortableName" -ForegroundColor Green
    }
    else {
        Write-Host "Warning: Portable binary not found at $RawBinaryPath" -ForegroundColor Red
    }
}

Write-Header "Build Completed!"
Write-Host "Output Directory: $OutputDir" -ForegroundColor Yellow

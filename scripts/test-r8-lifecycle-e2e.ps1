param(
    [string]$AppPath = "src-tauri\target\debug\mdi-cleaner-backend.exe",
    [string]$EvidenceDir = "artifacts\tauri-e2e-r8",
    [string]$RunId = ("run-{0}-{1}" -f ([DateTimeOffset]::Now.ToString('yyyyMMdd-HHmmss-fff')), $PID),
    [switch]$InjectCancelFailure,
    [switch]$ConcurrentOnly
)

$ErrorActionPreference = "Stop"
$ProjectRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot ".."))
$AppExecutable = [IO.Path]::GetFullPath((Join-Path $ProjectRoot $AppPath))
$EvidenceRoot = [IO.Path]::GetFullPath((Join-Path $ProjectRoot $EvidenceDir))
$Evidence = Join-Path $EvidenceRoot $RunId
$RuntimeParent = [IO.Path]::GetFullPath((Join-Path $ProjectRoot "tests\.runtime"))
$Runtime = [IO.Path]::GetFullPath((Join-Path $RuntimeParent ("r8-lifecycle-{0}" -f $PID)))
$OldGrant = $env:MDI_E2E_SESSION_ROOTS
$OldDelay = $env:MDI_E2E_COPY_DELAY_MS
$OldBrowserArgs = $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS
$OldCancelFailure = $env:MDI_E2E_CANCEL_FAILURE
$OldCancelAckDelay = $env:MDI_E2E_CANCEL_ACK_DELAY_MS
$OldWebViewData = $env:WEBVIEW2_USER_DATA_FOLDER
$Stage = "initializing"
$RunStopwatch = [Diagnostics.Stopwatch]::StartNew()
$Result = [ordered]@{
    runId = $RunId
    status = "running"
    stage = $Stage
    appSha256 = if (Test-Path -LiteralPath $AppExecutable) { (Get-FileHash -LiteralPath $AppExecutable -Algorithm SHA256).Hash } else { "" }
    injectedCancelFailure = [bool]$InjectCancelFailure
    startedAt = [DateTimeOffset]::Now.ToString('o')
}

Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -AssemblyName System.Windows.Forms
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class R8Mouse {
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint x, uint y, uint data, UIntPtr extra);
}
'@

function Get-AllElements($Root) {
    $Root.FindAll([Windows.Automation.TreeScope]::Descendants, [Windows.Automation.Condition]::TrueCondition)
}

function Find-ById($Root, [string]$AutomationId) {
    $condition = New-Object Windows.Automation.PropertyCondition([Windows.Automation.AutomationElement]::AutomationIdProperty, $AutomationId)
    $deadline = [DateTime]::UtcNow.AddSeconds(10)
    do {
        $element = $Root.FindFirst([Windows.Automation.TreeScope]::Descendants, $condition)
        if ($element) { return $element }
        Start-Sleep -Milliseconds 200
    } while ([DateTime]::UtcNow -lt $deadline)
    throw "UI automation id missing: $AutomationId"
}

function Has-ById($Root, [string]$AutomationId) {
    $condition = New-Object Windows.Automation.PropertyCondition([Windows.Automation.AutomationElement]::AutomationIdProperty, $AutomationId)
    $null -ne $Root.FindFirst([Windows.Automation.TreeScope]::Descendants, $condition)
}

function Get-ActiveTabId($Root) {
    $tabs = @(Get-AllElements $Root | Where-Object { $_.Current.ControlType.ProgrammaticName -eq 'ControlType.TabItem' })
    foreach ($tab in $tabs) {
        try {
            $pattern = $tab.GetCurrentPattern([Windows.Automation.SelectionItemPattern]::Pattern)
            if ($pattern.Current.IsSelected) { return $tab.Current.AutomationId.Substring('mdi-tab-'.Length) }
        } catch {}
    }
    if ($tabs.Count) { return $tabs[-1].Current.AutomationId.Substring('mdi-tab-'.Length) }
    throw "Selected tab automation id missing"
}

function Get-ActiveTabElement($Root) {
    $deadline = [DateTime]::UtcNow.AddSeconds(10)
    do {
        $tabs = @(Get-AllElements $Root | Where-Object { $_.Current.ControlType.ProgrammaticName -eq 'ControlType.TabItem' })
        foreach ($tab in $tabs) {
            try {
                $pattern = $tab.GetCurrentPattern([Windows.Automation.SelectionItemPattern]::Pattern)
                if ($pattern.Current.IsSelected) { return $tab }
            } catch {}
        }
        if ($tabs.Count) { return $tabs[0] }
        Start-Sleep -Milliseconds 200
    } while ([DateTime]::UtcNow -lt $deadline)
    throw "Selected tab element missing"
}

function Get-TabCount($Root) {
    @(Get-AllElements $Root | Where-Object { $_.Current.ControlType.ProgrammaticName -eq 'ControlType.TabItem' }).Count
}

function Get-TabAutomationIds($Root) {
    @((Get-AllElements $Root | Where-Object { $_.Current.ControlType.ProgrammaticName -eq 'ControlType.TabItem' }).Current.AutomationId)
}

function Get-SelectedTabIdStrict($Root) {
    $tabs = @(Get-AllElements $Root | Where-Object { $_.Current.ControlType.ProgrammaticName -eq 'ControlType.TabItem' })
    foreach ($tab in $tabs) {
        try {
            $pattern = $tab.GetCurrentPattern([Windows.Automation.SelectionItemPattern]::Pattern)
            if ($pattern.Current.IsSelected) { return $tab.Current.AutomationId.Substring('mdi-tab-'.Length) }
        } catch {}
    }
    return ''
}

function Get-TabLifecycleState($Root) {
    $label = (Find-ById $Root 'mdi-tab-lifecycle-state').Current.Name
    $reservedIds = @()
    $committedIds = @()
    $tabIds = @()
    if ($label -match 'reservedIds=([^;]*)') {
        $reservedIds = @($Matches[1].Split(',', [StringSplitOptions]::RemoveEmptyEntries))
    }
    if ($label -match 'committedIds=([^;]*)') {
        $committedIds = @($Matches[1].Split(',', [StringSplitOptions]::RemoveEmptyEntries))
    }
    if ($label -match 'tabIds=([^;]*)') {
        $tabIds = @($Matches[1].Split(',', [StringSplitOptions]::RemoveEmptyEntries))
    }
    $count = if ($label -match '^count=(\d+);') { [int]$Matches[1] } else { -1 }
    $active = if ($label -match ';active=([^;]+);') { $Matches[1] } else { '' }
    $valid = $label -match ';valid=(True|true);'
    $reserved = if ($label -match ';reserved=(\d+);') { [int]$Matches[1] } else { -1 }
    $focusSource = if ($label -match ';focusSource=([^;]*);') { $Matches[1] } else { '' }
    $focusTarget = if ($label -match ';focusTarget=([^;]*);') { $Matches[1] } else { '' }
    $focusRestored = $label -match ';focusRestored=(True|true);'
    [pscustomobject]@{ Label = $label; Count = $count; TabIds = $tabIds; ActiveTabId = $active; ActiveValid = $valid; Reserved = $reserved; ReservedIds = $reservedIds; CommittedIds = $committedIds; FocusSource = $focusSource; FocusTarget = $focusTarget; FocusRestored = $focusRestored }
}

function Wait-TabAddConvergence($Root, [int]$ExpectedCount, [string]$RequestedAt, [int]$TimeoutMs = 10000) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    $deadline = [DateTime]::UtcNow.AddMilliseconds($TimeoutMs)
    $state = $null
    $appTabIds = @()
    $uiaTabIds = @()
    $selectedTabId = ''
    $lastObservationError = ''
    $converged = $false
    do {
        try {
            $state = Get-TabLifecycleState $Root
            $appTabIds = @($state.TabIds | Sort-Object)
            $uiaTabIds = @(Get-TabAutomationIds $Root | ForEach-Object { $_.Substring('mdi-tab-'.Length) } | Sort-Object)
            $selectedTabId = Get-SelectedTabIdStrict $Root
            $sameIds = @(Compare-Object $appTabIds $uiaTabIds).Count -eq 0
            $converged = $state.Count -eq $ExpectedCount -and $state.ActiveValid -and $appTabIds.Count -eq $ExpectedCount -and $uiaTabIds.Count -eq $ExpectedCount -and $sameIds -and $selectedTabId -eq $state.ActiveTabId
            $lastObservationError = ''
        } catch {
            $lastObservationError = $_.Exception.Message
            $converged = $false
        }
        if (-not $converged) { Start-Sleep -Milliseconds 50 }
    } while (-not $converged -and [DateTime]::UtcNow -lt $deadline)
    $timer.Stop()
    [pscustomobject]@{
        passed = $converged
        requestedAt = $RequestedAt
        expectedCount = $ExpectedCount
        appCount = if ($state) { $state.Count } else { -1 }
        appTabIds = $appTabIds
        activeTabId = if ($state) { $state.ActiveTabId } else { '' }
        uiaCount = $uiaTabIds.Count
        uiaTabIds = $uiaTabIds
        selectedTabId = $selectedTabId
        convergenceMs = $timer.ElapsedMilliseconds
        lifecycleState = if ($state) { $state.Label } else { '' }
        observationError = $lastObservationError
        error = if ($converged) { '' } else { 'TAB_ADD_PROJECTION_CONVERGENCE_TIMEOUT' }
    }
}

function Wait-TabProjectionConvergence($Root, [string]$Source, [string]$ClosedTabId) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    $deadline = [DateTime]::UtcNow.AddSeconds(10)
    $expectedFocusSource = if ($Source -eq 'uia-programmatic-invoke') { 'mouse-x' } else { $Source }
    do {
        $state = Get-TabLifecycleState $Root
        $appTabIds = @($state.TabIds | Sort-Object)
        $uiaTabIds = @(Get-TabAutomationIds $Root | ForEach-Object { $_.Substring('mdi-tab-'.Length) } | Sort-Object)
        $selectedTabId = Get-SelectedTabIdStrict $Root
        $focusedAutomationId = try { [Windows.Automation.AutomationElement]::FocusedElement.Current.AutomationId } catch { '' }
        $ledger = Find-ById $Root 'mdi-tab-lifecycle-state'
        $liveSetting = 'NotSupported'
        try {
            $liveValue = $ledger.GetCurrentPropertyValue([Windows.Automation.AutomationElementIdentifiers]::LiveSettingProperty, $true)
            if ($liveValue -and $liveValue -isnot [Exception]) { $liveSetting = $liveValue.ToString() }
        } catch {}
        $sameIds = @(Compare-Object $appTabIds $uiaTabIds).Count -eq 0
        $converged = $state.Count -eq 1 -and $state.ActiveValid -and $state.CommittedIds -contains $ClosedTabId -and $state.FocusSource -eq $expectedFocusSource -and $state.FocusTarget -eq $state.ActiveTabId -and $state.FocusRestored -and $sameIds -and $selectedTabId -eq $state.ActiveTabId -and $focusedAutomationId -eq "mdi-tab-$($state.ActiveTabId)" -and $liveSetting -match 'Off|0|NotSupported'
        if (-not $converged) { Start-Sleep -Milliseconds 50 }
    } while (-not $converged -and [DateTime]::UtcNow -lt $deadline)
    $timer.Stop()
    [pscustomobject]@{ passed = $converged; source = $Source; expectedFocusSource = $expectedFocusSource; reportedFocusSource = $state.FocusSource; closedTabId = $ClosedTabId; appTabIds = $appTabIds; activeTabId = $state.ActiveTabId; uiaTabIds = $uiaTabIds; selectedTabId = $selectedTabId; focusedAutomationId = $focusedAutomationId; ledgerControlType = $ledger.Current.ControlType.ProgrammaticName; ledgerLiveSetting = $liveSetting; convergenceMs = $timer.ElapsedMilliseconds; lifecycleState = $state.Label; error = if ($converged) { '' } else { 'TAB_PROJECTION_CONVERGENCE_TIMEOUT' } }
}

function Wait-TabReserved($Root, [string]$TabId, [int]$TimeoutMs = 2000) {
    $deadline = [DateTime]::UtcNow.AddMilliseconds($TimeoutMs)
    do {
        $state = Get-TabLifecycleState $Root
        if ($state.ReservedIds -contains $TabId) { return $state }
        Start-Sleep -Milliseconds 25
    } while ([DateTime]::UtcNow -lt $deadline)
    throw "Tab reservation acceptance missing: $TabId / $($state.Label)"
}

function Wait-KeyboardFocus($Element, [int]$TimeoutMs = 1500) {
    $deadline = [DateTime]::UtcNow.AddMilliseconds($TimeoutMs)
    do {
        if ($Element.Current.HasKeyboardFocus) { return $true }
        $Element.SetFocus()
        Start-Sleep -Milliseconds 25
    } while ([DateTime]::UtcNow -lt $deadline)
    return $false
}

function Click-Element($Element) {
    $rect = $Element.Current.BoundingRectangle
    [R8Mouse]::SetCursorPos([int]($rect.Left + $rect.Width / 2), [int]($rect.Top + $rect.Height / 2)) | Out-Null
    [R8Mouse]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero)
    [R8Mouse]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 200
}

function Invoke-Element($Element) {
    $pattern = $Element.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern)
    $pattern.Invoke()
    Start-Sleep -Milliseconds 100
}

function DoubleClick-Element($Element) {
    Click-Element $Element
    Start-Sleep -Milliseconds 80
    Click-Element $Element
}

function Get-PaneGroup($Root, [string]$Side) {
    $id = if ($Side -eq 'left') { 'mdi-left-pane' } else { 'mdi-right-pane' }
    $condition = New-Object Windows.Automation.PropertyCondition([Windows.Automation.AutomationElement]::AutomationIdProperty, $id)
    $deadline = [DateTime]::UtcNow.AddSeconds(10)
    do {
        $pane = $Root.FindFirst([Windows.Automation.TreeScope]::Descendants, $condition)
        if ($pane) { return $pane }
        Start-Sleep -Milliseconds 200
    } while ([DateTime]::UtcNow -lt $deadline)
    throw "Pane automation id missing: $id"
}

function Get-IconButton($Root) {
    Find-ById $Root "mdi-view-icons"
}

function Start-TestApp([string]$GrantRoot, [int]$DelayMs = 0, [bool]$CancelFailure = $false, [int]$CancelAckDelayMs = 0) {
    $env:MDI_E2E_SESSION_ROOTS = $GrantRoot
    $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--force-renderer-accessibility'
    $env:WEBVIEW2_USER_DATA_FOLDER = Join-Path $GrantRoot '.webview2'
    if ($DelayMs -gt 0) { $env:MDI_E2E_COPY_DELAY_MS = [string]$DelayMs } else { Remove-Item Env:MDI_E2E_COPY_DELAY_MS -ErrorAction SilentlyContinue }
    if ($CancelFailure) { $env:MDI_E2E_CANCEL_FAILURE = '1' } else { Remove-Item Env:MDI_E2E_CANCEL_FAILURE -ErrorAction SilentlyContinue }
    if ($CancelAckDelayMs -gt 0) { $env:MDI_E2E_CANCEL_ACK_DELAY_MS = [string]$CancelAckDelayMs } else { Remove-Item Env:MDI_E2E_CANCEL_ACK_DELAY_MS -ErrorAction SilentlyContinue }
    for ($attempt = 1; $attempt -le 3; $attempt++) {
        $process = Start-Process -FilePath $AppExecutable -PassThru
        $deadline = [DateTime]::UtcNow.AddSeconds(30)
        do { Start-Sleep -Milliseconds 250; $process.Refresh() } while (-not $process.HasExited -and $process.MainWindowHandle -eq 0 -and [DateTime]::UtcNow -lt $deadline)
        if (-not $process.HasExited -and $process.MainWindowHandle -ne 0) {
            $root = [Windows.Automation.AutomationElement]::FromHandle($process.MainWindowHandle)
            $readyDeadline = [DateTime]::UtcNow.AddSeconds(10)
            $grantLabel = [IO.Path]::GetFileName($GrantRoot).ToLowerInvariant()
            do {
                $lifecycleReady = (Has-ById $root 'mdi-tab-lifecycle-state') -and (Find-ById $root 'mdi-tab-lifecycle-state').Current.Name -match ';hydrated=(True|true)$'
                $ready = (Has-ById $root 'mdi-left-pane') -and (Has-ById $root 'mdi-right-pane') -and (Has-ById $root "mdi-tree-root-session-$grantLabel") -and $lifecycleReady
                if (-not $ready) { Start-Sleep -Milliseconds 200 }
            } while (-not $ready -and [DateTime]::UtcNow -lt $readyDeadline)
            if ($ready) { return [pscustomobject]@{ Process = $process; Root = $root; StartupAttempt = $attempt } }
        }
        Stop-TestApp $process
    }
    throw "Tauri accessibility tree did not become ready after 3 attempts"
}

function Enter-TreeRoot($Root, [string]$Name) {
    $tree = Find-ById $Root ("mdi-tree-root-session-{0}" -f $Name.ToLowerInvariant())
    Click-Element $tree; Start-Sleep -Milliseconds 700
}

function Find-FileItemByIndex($Root, [string]$TabId, [string]$Side, [int]$Index, [string]$ExpectedName) {
    $automationId = "mdi-file-$TabId-$Side-$Index"
    $condition = New-Object Windows.Automation.PropertyCondition([Windows.Automation.AutomationElement]::AutomationIdProperty, $automationId)
    $deadline = [DateTime]::UtcNow.AddSeconds(10)
    do {
        $element = $Root.FindFirst([Windows.Automation.TreeScope]::Descendants, $condition)
        if ($element -and $element.Current.Name -eq $ExpectedName) { return $element }
        Start-Sleep -Milliseconds 100
    } while ([DateTime]::UtcNow -lt $deadline)
    throw "Exact file item missing: $automationId / $ExpectedName"
}

function Enter-ListFolderByIndex($Root, [string]$TabId, [string]$Side, [int]$Index, [string]$ExpectedName) {
    DoubleClick-Element (Find-FileItemByIndex $Root $TabId $Side $Index $ExpectedName)
    Start-Sleep -Milliseconds 300
}

function Stop-TestApp($Process) {
    if ($Process -and -not $Process.HasExited) { Stop-Process -Id $Process.Id -Force; $Process.WaitForExit() }
}

function Send-AppKeys($Process, [string]$Keys) {
    $shell = New-Object -ComObject WScript.Shell
    if (-not $shell.AppActivate($Process.Id)) { throw "Could not activate Tauri app" }
    Start-Sleep -Milliseconds 100
    [Windows.Forms.SendKeys]::SendWait($Keys)
}

function Test-TabFocusSource([string]$Source) {
    $safeSource = $Source.Replace(':', '-').Replace('/', '-')
    $grantRoot = Join-Path $Runtime "focus-$safeSource"
    [IO.Directory]::CreateDirectory($grantRoot) | Out-Null
    $app = Start-TestApp $grantRoot
    try {
        $initialIds = @(Get-TabAutomationIds $app.Root)
        Click-Element (Find-ById $app.Root 'mdi-tab-add')
        $tabDeadline = [DateTime]::UtcNow.AddSeconds(5)
        do {
            Start-Sleep -Milliseconds 50
            $newIds = @(Get-TabAutomationIds $app.Root)
            $closeAutomationId = @($newIds | Where-Object { $_ -notin $initialIds }) | Select-Object -First 1
        } while (-not $closeAutomationId -and [DateTime]::UtcNow -lt $tabDeadline)
        if (-not $closeAutomationId) { throw "Focus source tab setup failed: $Source" }
        $closeTabId = $closeAutomationId.Substring('mdi-tab-'.Length)
        $closeTab = Find-ById $app.Root $closeAutomationId
        Click-Element $closeTab
        switch ($Source) {
            'mouse-x' { Click-Element (Find-ById $app.Root "mdi-tab-close-$closeTabId") }
            'tab-delete' {
                if (-not (Wait-KeyboardFocus $closeTab)) { throw "Delete focus missing: $closeTabId" }
                Send-AppKeys $app.Process '{DELETE}'
            }
            'ctrl-w' {
                if (-not (Wait-KeyboardFocus $closeTab)) { throw "Ctrl+W focus missing: $closeTabId" }
                Send-AppKeys $app.Process '^w'
            }
            'uia-programmatic-invoke' { Invoke-Element (Find-ById $app.Root "mdi-tab-close-$closeTabId") }
            default { throw "Unknown focus source: $Source" }
        }
        $convergence = Wait-TabProjectionConvergence $app.Root $Source $closeTabId
        Save-UiEvidence $app.Process "focus-$safeSource"
        return $convergence
    } finally {
        Stop-TestApp $app.Process
    }
}

function Save-UiEvidence($Process, [string]$Prefix) {
    if (-not (Get-Command winapp -ErrorAction SilentlyContinue)) { return }
    & winapp ui inspect -a $Process.Id --depth 8 --json | Out-File -LiteralPath (Join-Path $Evidence "$Prefix-tree.json") -Encoding utf8
    & winapp ui screenshot -a $Process.Id --output (Join-Path $Evidence "$Prefix.png")
}

function Write-Result {
    $Result.stage = $Stage
    $Result.durationMs = $RunStopwatch.ElapsedMilliseconds
    [IO.Directory]::CreateDirectory($Evidence) | Out-Null
    $Result | ConvertTo-Json -Depth 6 | Out-File -LiteralPath (Join-Path $Evidence "result.json") -Encoding utf8
    $Result | ConvertTo-Json -Depth 6 | Out-File -LiteralPath (Join-Path $EvidenceRoot "latest.json") -Encoding utf8
}

try {
    if (-not (Test-Path -LiteralPath $AppExecutable -PathType Leaf)) { throw "Debug Tauri app missing: $AppExecutable" }
    if (-not $Runtime.StartsWith($RuntimeParent + "\", [StringComparison]::OrdinalIgnoreCase)) { throw "Unsafe runtime path: $Runtime" }
    [IO.Directory]::CreateDirectory($EvidenceRoot) | Out-Null
    [IO.Directory]::CreateDirectory($Evidence) | Out-Null
    Write-Result
    if (-not $InjectCancelFailure) {
    if (-not $ConcurrentOnly) {
    $Stage = "icons-dnd"
    [IO.Directory]::CreateDirectory((Join-Path $Runtime "dnd\source")) | Out-Null
    [IO.Directory]::CreateDirectory((Join-Path $Runtime "dnd\target")) | Out-Null
    [IO.File]::WriteAllText((Join-Path $Runtime "dnd\source\drag.txt"), "drag-fixture", [Text.UTF8Encoding]::new($false))

    $app = Start-TestApp (Join-Path $Runtime "dnd")
    try {
        Click-Element (Get-PaneGroup $app.Root "left")
        $tabId = Get-ActiveTabId $app.Root
        Enter-TreeRoot $app.Root "dnd"
        Enter-ListFolderByIndex $app.Root $tabId "left" 0 "source"
        Click-Element (Get-IconButton $app.Root)
        Click-Element (Get-PaneGroup $app.Root "right")
        Enter-TreeRoot $app.Root "dnd"
        Enter-ListFolderByIndex $app.Root $tabId "right" 1 "target"
        Click-Element (Get-IconButton $app.Root)
        Click-Element (Get-PaneGroup $app.Root "left")
        Start-Sleep -Milliseconds 250
        $source = Find-FileItemByIndex $app.Root $tabId "left" 0 "drag.txt"
        $targetList = Get-PaneGroup $app.Root "right"
        $sourceRect = $source.Current.BoundingRectangle; $targetRect = $targetList.Current.BoundingRectangle
        $sx = [int]($sourceRect.Left + $sourceRect.Width / 2); $sy = [int]($sourceRect.Top + $sourceRect.Height / 2)
        $tx = [int]($targetRect.Left + $targetRect.Width / 2); $ty = [int]($targetRect.Top + $targetRect.Height / 2)
        [R8Mouse]::SetCursorPos($sx, $sy) | Out-Null; [R8Mouse]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero)
        1..15 | ForEach-Object { [R8Mouse]::SetCursorPos([int]($sx + ($tx - $sx) * $_ / 15), [int]($sy + ($ty - $sy) * $_ / 15)) | Out-Null; Start-Sleep -Milliseconds 50 }
        $badgeObserved = $null -ne (Find-ById $app.Root "mdi-drop-operation-badge")
        [R8Mouse]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Seconds 2
        $dndPassed = $badgeObserved -and -not (Test-Path (Join-Path $Runtime "dnd\source\drag.txt")) -and (Test-Path (Join-Path $Runtime "dnd\target\drag.txt"))
        Save-UiEvidence $app.Process "icons-dnd"
    } finally { Stop-TestApp $app.Process }
    if (-not $dndPassed) { throw "Icons DnD E2E failed" }

    $Stage = "job-remount"
    [IO.Directory]::CreateDirectory((Join-Path $Runtime "job\source")) | Out-Null
    [IO.Directory]::CreateDirectory((Join-Path $Runtime "job\target")) | Out-Null
    $stream = [IO.File]::Create((Join-Path $Runtime "job\source\slow.bin")); $stream.SetLength(100MB); $stream.Dispose()
    $app = Start-TestApp (Join-Path $Runtime "job") 10
    try {
        Click-Element (Get-PaneGroup $app.Root "left")
        $tabId = Get-ActiveTabId $app.Root
        Enter-TreeRoot $app.Root "job"; Enter-ListFolderByIndex $app.Root $tabId "left" 0 "source"
        $file = Find-FileItemByIndex $app.Root $tabId "left" 0 "slow.bin"; Click-Element $file; Click-Element (Find-ById $app.Root 'mdi-ribbon-copy')
        Click-Element (Get-PaneGroup $app.Root "right"); Enter-TreeRoot $app.Root "job"; Enter-ListFolderByIndex $app.Root $tabId "right" 1 "target"
        $ownerTabId = Get-ActiveTabId $app.Root
        Click-Element (Find-ById $app.Root 'mdi-ribbon-paste'); Start-Sleep -Milliseconds 400
        $beforeRemountIds = @(Get-TabAutomationIds $app.Root)
        Click-Element (Find-ById $app.Root 'mdi-tab-add')
        $remountTabDeadline = [DateTime]::UtcNow.AddSeconds(5)
        do {
            Start-Sleep -Milliseconds 200
            $afterRemountIds = @(Get-TabAutomationIds $app.Root)
            $newTabAutomationId = @($afterRemountIds | Where-Object { $_ -notin $beforeRemountIds }) | Select-Object -First 1
        } while (-not $newTabAutomationId -and [DateTime]::UtcNow -lt $remountTabDeadline)
        if (-not $newTabAutomationId) { throw "Remount tab automation id missing" }
        $newTabId = $newTabAutomationId.Substring('mdi-tab-'.Length)
        Click-Element (Find-ById $app.Root "mdi-tab-close-$newTabId")
        Start-Sleep -Milliseconds 500
        $progressElement = Find-ById $app.Root "mdi-job-replay-$ownerTabId-right"
        $progressSnapshot = $progressElement.Current.Name
        $progressReplayed = $progressSnapshot -notmatch ';0/0;'
        $cancelReplayed = $progressSnapshot -match 'cancelling=(False|false)'
        $deadline = [DateTime]::UtcNow.AddSeconds(25)
        do { Start-Sleep -Milliseconds 250; $copyCompleted = (Test-Path (Join-Path $Runtime "job\target\slow.bin")) -and (Get-Item (Join-Path $Runtime "job\target\slow.bin")).Length -eq 100MB } while (-not $copyCompleted -and [DateTime]::UtcNow -lt $deadline)
        $remountPassed = $progressReplayed -and $cancelReplayed -and $copyCompleted
        Save-UiEvidence $app.Process "job-remount"
    } finally { Stop-TestApp $app.Process }
    if (-not $remountPassed) { throw "Job remount E2E failed: progress=$progressReplayed cancel=$cancelReplayed completed=$copyCompleted" }
    }

    $Stage = "concurrent-close-barrier"
    [IO.Directory]::CreateDirectory((Join-Path $Runtime "concurrent\source")) | Out-Null
    [IO.Directory]::CreateDirectory((Join-Path $Runtime "concurrent\target")) | Out-Null
    $stream = [IO.File]::Create((Join-Path $Runtime "concurrent\source\barrier.bin")); $stream.SetLength(100MB); $stream.Dispose()
    $app = Start-TestApp (Join-Path $Runtime "concurrent") 10 $false 5000
    try {
        $tabAddArtifacts = [Collections.ArrayList]::new()
        $Result.concurrentClose = @{ passed = $false; tabAddConvergence = $tabAddArtifacts; inputs = @() }
        Write-Result
        foreach ($expectedCount in 2..4) {
            $requestedAt = [DateTimeOffset]::Now.ToString('o')
            Click-Element (Find-ById $app.Root 'mdi-tab-add')
            $tabAdd = Wait-TabAddConvergence $app.Root $expectedCount $requestedAt
            $null = $tabAddArtifacts.Add($tabAdd)
            Write-Result
            if (-not $tabAdd.passed) {
                throw "Concurrent close tab-add convergence failed: expected=$expectedCount app=$($tabAdd.appCount) uia=$($tabAdd.uiaCount) error=$($tabAdd.error)"
            }
        }
        $allTabIds = @(Get-TabAutomationIds $app.Root)
        if ($allTabIds.Count -ne 4) { throw "Concurrent close setup expected 4 tabs, got $($allTabIds.Count)" }
        $jobTabAutomationId = (Get-ActiveTabElement $app.Root).Current.AutomationId
        $jobTabId = $jobTabAutomationId.Substring('mdi-tab-'.Length)
        $otherTabIds = @($allTabIds | Where-Object { $_ -ne $jobTabAutomationId })

        Click-Element (Get-PaneGroup $app.Root "left")
        Enter-TreeRoot $app.Root "concurrent"; Enter-ListFolderByIndex $app.Root $jobTabId "left" 0 "source"
        $file = Find-FileItemByIndex $app.Root $jobTabId "left" 0 "barrier.bin"; Click-Element $file; Click-Element (Find-ById $app.Root 'mdi-ribbon-copy')
        Click-Element (Get-PaneGroup $app.Root "right"); Enter-TreeRoot $app.Root "concurrent"; Enter-ListFolderByIndex $app.Root $jobTabId "right" 1 "target"
        Click-Element (Find-ById $app.Root 'mdi-ribbon-paste')
        $startDeadline = [DateTime]::UtcNow.AddSeconds(10)
        do {
            Start-Sleep -Milliseconds 100
            $stagingStarted = @(Get-ChildItem (Join-Path $Runtime "concurrent\target") -Force -ErrorAction SilentlyContinue | Where-Object { $_.Name -like '*.mdi-tmp-*' }).Count -gt 0
        } while (-not $stagingStarted -and [DateTime]::UtcNow -lt $startDeadline)
        if (-not $stagingStarted) { throw "Concurrent close copy did not enter staging" }

        $inputArtifacts = [Collections.ArrayList]::new()
        $Result.concurrentClose = @{ passed = $false; tabAddConvergence = $tabAddArtifacts; inputs = $inputArtifacts }

        $mouseInput = [ordered]@{ source = 'mouse-x'; tabId = $jobTabId; requested = $true; focusRequired = $false; focused = $null; accepted = $false; reserved = $false; committed = $false; error = ''; requestedAt = [DateTimeOffset]::Now.ToString('o'); acceptedAt = ''; lifecycleState = '' }
        $null = $inputArtifacts.Add($mouseInput); Write-Result
        try {
            Click-Element (Find-ById $app.Root "mdi-tab-close-$jobTabId")
            $state = Wait-TabReserved $app.Root $jobTabId
            $mouseInput.accepted = $true; $mouseInput.reserved = $true; $mouseInput.acceptedAt = [DateTimeOffset]::Now.ToString('o'); $mouseInput.lifecycleState = $state.Label; Write-Result
        } catch { $mouseInput.error = $_.Exception.Message; Write-Result; throw }

        $deleteTabId = $otherTabIds[0].Substring('mdi-tab-'.Length)
        $deleteInput = [ordered]@{ source = 'tab-delete'; tabId = $deleteTabId; requested = $true; focusRequired = $true; focused = $false; accepted = $false; reserved = $false; committed = $false; error = ''; requestedAt = [DateTimeOffset]::Now.ToString('o'); acceptedAt = ''; lifecycleState = '' }
        $null = $inputArtifacts.Add($deleteInput); Write-Result
        try {
            $deleteTab = Find-ById $app.Root $otherTabIds[0]
            Click-Element $deleteTab
            $deleteInput.focused = Wait-KeyboardFocus $deleteTab
            if (-not $deleteInput.focused) { throw "Delete target keyboard focus missing: $deleteTabId" }
            Send-AppKeys $app.Process '{DELETE}'
            $state = Wait-TabReserved $app.Root $deleteTabId
            $deleteInput.accepted = $true; $deleteInput.reserved = $true; $deleteInput.acceptedAt = [DateTimeOffset]::Now.ToString('o'); $deleteInput.lifecycleState = $state.Label; Write-Result
        } catch { $deleteInput.error = $_.Exception.Message; Write-Result; throw }

        $invokeTabId = $otherTabIds[1].Substring('mdi-tab-'.Length)
        $invokeInput = [ordered]@{ source = 'uia-programmatic-invoke'; tabId = $invokeTabId; requested = $true; focusRequired = $false; focused = $null; accepted = $false; reserved = $false; committed = $false; error = ''; requestedAt = [DateTimeOffset]::Now.ToString('o'); acceptedAt = ''; lifecycleState = '' }
        $null = $inputArtifacts.Add($invokeInput); Write-Result
        try {
            Invoke-Element (Find-ById $app.Root "mdi-tab-close-$invokeTabId")
            $state = Wait-TabReserved $app.Root $invokeTabId
            $invokeInput.accepted = $true; $invokeInput.reserved = $true; $invokeInput.acceptedAt = [DateTimeOffset]::Now.ToString('o'); $invokeInput.lifecycleState = $state.Label; Write-Result
        } catch { $invokeInput.error = $_.Exception.Message; Write-Result; throw }

        $remainingClose = Find-ById $app.Root ("mdi-tab-close-{0}" -f $otherTabIds[2].Substring('mdi-tab-'.Length))
        $minimumReservationDisabled = -not $remainingClose.Current.IsEnabled

        $closeDeadline = [DateTime]::UtcNow.AddSeconds(25)
        do {
            Start-Sleep -Milliseconds 100
            $terminalState = Get-TabLifecycleState $app.Root
            $allInputsCommitted = @($inputArtifacts | Where-Object { $terminalState.CommittedIds -notcontains $_.tabId }).Count -eq 0
            $closeTerminal = $terminalState.Count -eq 1 -and $terminalState.ActiveValid -and $terminalState.Reserved -eq 0 -and $terminalState.ReservedIds.Count -eq 0 -and $allInputsCommitted -and $terminalState.Label -match ';hydrated=(True|true)$'
        } while (-not $closeTerminal -and [DateTime]::UtcNow -lt $closeDeadline)
        $concurrentTabCount = Get-TabCount $app.Root
        $concurrentTabIds = @(Get-TabAutomationIds $app.Root)
        $uiaActiveTabId = Get-ActiveTabId $app.Root
        $concurrentActiveTabId = $terminalState.ActiveTabId
        $concurrentLifecycleState = $terminalState.Label
        foreach ($inputArtifact in $inputArtifacts) { $inputArtifact.committed = $terminalState.CommittedIds -contains $inputArtifact.tabId }
        Start-Sleep -Seconds 2
        $concurrentTargetExists = Test-Path (Join-Path $Runtime "concurrent\target\barrier.bin")
        $concurrentStagingEntries = @(Get-ChildItem (Join-Path $Runtime "concurrent\target") -Force -ErrorAction SilentlyContinue | Where-Object { $_.Name -like '*.mdi-tmp-*' }).Count
        $inputArtifactsPassed = @($inputArtifacts | Where-Object { -not $_.accepted -or -not $_.reserved -or -not $_.committed -or $_.error }).Count -eq 0
        $uiaSynchronized = $concurrentTabCount -eq 1 -and $concurrentTabIds.Count -eq 1 -and $concurrentTabIds[0] -eq "mdi-tab-$concurrentActiveTabId" -and $uiaActiveTabId -eq $concurrentActiveTabId
        $concurrentClosePassed = $closeTerminal -and $inputArtifactsPassed -and $minimumReservationDisabled -and -not $concurrentTargetExists -and $concurrentStagingEntries -eq 0 -and -not $app.Process.HasExited
        Save-UiEvidence $app.Process "concurrent-close-barrier"
    } finally { Stop-TestApp $app.Process }
    $Result.concurrentClose = @{ passed = $concurrentClosePassed; tabAddConvergence = $tabAddArtifacts; inputs = $inputArtifacts; tabCount = $terminalState.Count; activeTabId = $concurrentActiveTabId; lifecycleState = $concurrentLifecycleState; minimumReservationDisabled = $minimumReservationDisabled; targetExists = $concurrentTargetExists; stagingEntries = $concurrentStagingEntries; uia = @{ synchronized = $uiaSynchronized; tabCount = $concurrentTabCount; tabIds = $concurrentTabIds; activeTabId = $uiaActiveTabId } }
    Write-Result
    if (-not $concurrentClosePassed) { throw "Concurrent close barrier failed: tabs=$concurrentTabCount active=$concurrentActiveTabId state=$concurrentLifecycleState disabled=$minimumReservationDisabled target=$concurrentTargetExists staging=$concurrentStagingEntries" }
    $Stage = 'focus-restoration'
    $focusSources = @('mouse-x', 'tab-delete', 'ctrl-w', 'uia-programmatic-invoke')
    $focusResults = @($focusSources | ForEach-Object { Test-TabFocusSource $_ })
    $Result.focusConvergence = @{ passed = @($focusResults | Where-Object { -not $_.passed }).Count -eq 0; budgetMs = 10000; sources = $focusResults }
    Write-Result
    if (-not $Result.focusConvergence.passed) { throw "Tab focus convergence gate failed: $(@($focusResults | Where-Object { -not $_.passed } | ForEach-Object { $_.source + ':' + $_.error }) -join ',')" }
    if ($ConcurrentOnly) {
        $Result.status = 'passed'; $Result.completedAt = [DateTimeOffset]::Now.ToString('o'); Write-Result
        return
    }
    }

    $Stage = "keyboard-close"
    [IO.Directory]::CreateDirectory((Join-Path $Runtime "close\source")) | Out-Null
    [IO.Directory]::CreateDirectory((Join-Path $Runtime "close\target")) | Out-Null
    $stream = [IO.File]::Create((Join-Path $Runtime "close\source\cancel.bin")); $stream.SetLength(100MB); $stream.Dispose()
    $app = Start-TestApp (Join-Path $Runtime "close") 10 ([bool]$InjectCancelFailure)
    try {
        $initialTabElement = Get-ActiveTabElement $app.Root
        $initialTabIds = @(Get-TabAutomationIds $app.Root)
        $initialTabElement.SetFocus()
        Click-Element (Find-ById $app.Root 'mdi-tab-add')
        $tabDeadline = [DateTime]::UtcNow.AddSeconds(5)
        do {
            Start-Sleep -Milliseconds 200
            $newTabIds = @(Get-TabAutomationIds $app.Root)
            $jobTabAutomationId = @($newTabIds | Where-Object { $_ -notin $initialTabIds }) | Select-Object -First 1
        } while (-not $jobTabAutomationId -and [DateTime]::UtcNow -lt $tabDeadline)
        if (-not $jobTabAutomationId) { throw "New job tab automation id missing" }
        $jobTabId = $jobTabAutomationId.Substring('mdi-tab-'.Length)
        Click-Element (Find-ById $app.Root $jobTabAutomationId)
        Click-Element (Get-PaneGroup $app.Root "left")
        Enter-TreeRoot $app.Root "close"; Enter-ListFolderByIndex $app.Root $jobTabId "left" 0 "source"
        $tabId = Get-ActiveTabId $app.Root
        $file = Find-FileItemByIndex $app.Root $jobTabId "left" 0 "cancel.bin"; Click-Element $file; Click-Element (Find-ById $app.Root 'mdi-ribbon-copy')
        Click-Element (Get-PaneGroup $app.Root "right"); Enter-TreeRoot $app.Root "close"; Enter-ListFolderByIndex $app.Root $jobTabId "right" 1 "target"
        Click-Element (Find-ById $app.Root 'mdi-ribbon-paste')
        $startDeadline = [DateTime]::UtcNow.AddSeconds(10)
        do {
            Start-Sleep -Milliseconds 100
            $stagingStarted = @(Get-ChildItem (Join-Path $Runtime "close\target") -Force -ErrorAction SilentlyContinue | Where-Object { $_.Name -like '*.mdi-tmp-*' }).Count -gt 0
        } while (-not $stagingStarted -and [DateTime]::UtcNow -lt $startDeadline)
        if (-not $stagingStarted) { throw "Copy backend did not create staging before close" }
        if (-not (Has-ById $app.Root $jobTabAutomationId)) { throw "Job tab disappeared before close" }
        (Find-ById $app.Root $jobTabAutomationId).SetFocus()
        Send-AppKeys $app.Process '^w'
        if ($InjectCancelFailure) {
            Start-Sleep -Seconds 1
            $jobTabRemained = Has-ById $app.Root $jobTabAutomationId
            $failureDeadline = [DateTime]::UtcNow.AddSeconds(20)
            do { Start-Sleep -Milliseconds 250; $targetAfterClose = Test-Path (Join-Path $Runtime "close\target\cancel.bin") } while (-not $targetAfterClose -and [DateTime]::UtcNow -lt $failureDeadline)
            $failureInjectionObserved = $jobTabRemained -and $targetAfterClose
            if (-not $failureInjectionObserved) { throw "Cancel failure did not keep tab tracked" }
            $Result.cancelFailure = @{ tabRemained = $jobTabRemained; targetCompleted = $targetAfterClose; cancelRejected = $true }
            throw "EXPECTED_CANCEL_FAILURE_INJECTION"
        }
        $closeDeadline = [DateTime]::UtcNow.AddSeconds(20)
        do { Start-Sleep -Milliseconds 200; $jobTabRemained = Has-ById $app.Root $jobTabAutomationId } while ($jobTabRemained -and [DateTime]::UtcNow -lt $closeDeadline)
        Start-Sleep -Seconds 2
        $targetAfterClose = Test-Path (Join-Path $Runtime "close\target\cancel.bin")
        $stagingAfterClose = @(Get-ChildItem (Join-Path $Runtime "close\target") -Force -ErrorAction SilentlyContinue | Where-Object { $_.Name -like '*.mdi-tmp-*' }).Count
        $keyboardClosePassed = -not $jobTabRemained -and -not $targetAfterClose -and $stagingAfterClose -eq 0
        Save-UiEvidence $app.Process "keyboard-close"
    } finally { Stop-TestApp $app.Process }
    if (-not $keyboardClosePassed) { throw "Keyboard close cancellation failed: tabRemained=$jobTabRemained target=$targetAfterClose staging=$stagingAfterClose" }

    $Result.status = "passed"
    $Result.iconsDnd = @{ passed = $dndPassed; badgeObserved = $badgeObserved }
    $Result.jobRemount = @{ passed = $remountPassed; progressReplayed = $progressReplayed; progressSnapshot = $progressSnapshot; cancelReplayed = $cancelReplayed; completed = $copyCompleted }
    $Result.keyboardClose = @{ passed = $keyboardClosePassed; jobTabAutomationId = $jobTabAutomationId; tabRemained = $jobTabRemained; targetExists = $targetAfterClose; stagingEntries = $stagingAfterClose }
    $Result.completedAt = [DateTimeOffset]::Now.ToString('o')
    Write-Result
}
catch {
    $Result.status = "failed"
    $Result.stage = $Stage
    $Result.error = $_.Exception.Message
    $Result.expectedFailureObserved = [bool]($InjectCancelFailure -and $_.Exception.Message -eq 'EXPECTED_CANCEL_FAILURE_INJECTION')
    $Result.completedAt = [DateTimeOffset]::Now.ToString('o')
    Write-Result
    throw
}
finally {
    if ($null -eq $OldGrant) { Remove-Item Env:MDI_E2E_SESSION_ROOTS -ErrorAction SilentlyContinue } else { $env:MDI_E2E_SESSION_ROOTS = $OldGrant }
    if ($null -eq $OldDelay) { Remove-Item Env:MDI_E2E_COPY_DELAY_MS -ErrorAction SilentlyContinue } else { $env:MDI_E2E_COPY_DELAY_MS = $OldDelay }
    if ($null -eq $OldBrowserArgs) { Remove-Item Env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS -ErrorAction SilentlyContinue } else { $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = $OldBrowserArgs }
    if ($null -eq $OldCancelFailure) { Remove-Item Env:MDI_E2E_CANCEL_FAILURE -ErrorAction SilentlyContinue } else { $env:MDI_E2E_CANCEL_FAILURE = $OldCancelFailure }
    if ($null -eq $OldCancelAckDelay) { Remove-Item Env:MDI_E2E_CANCEL_ACK_DELAY_MS -ErrorAction SilentlyContinue } else { $env:MDI_E2E_CANCEL_ACK_DELAY_MS = $OldCancelAckDelay }
    if ($null -eq $OldWebViewData) { Remove-Item Env:WEBVIEW2_USER_DATA_FOLDER -ErrorAction SilentlyContinue } else { $env:WEBVIEW2_USER_DATA_FOLDER = $OldWebViewData }
    if (Test-Path -LiteralPath $Runtime) {
        $cleanupDeadline = [DateTime]::UtcNow.AddSeconds(15)
        do {
            try { [IO.Directory]::Delete($Runtime, $true); $cleanupError = $null } catch { $cleanupError = $_; Start-Sleep -Milliseconds 250 }
        } while ((Test-Path -LiteralPath $Runtime) -and [DateTime]::UtcNow -lt $cleanupDeadline)
        if (Test-Path -LiteralPath $Runtime) { throw $cleanupError }
    }
    Write-Result
}

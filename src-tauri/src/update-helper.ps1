$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName PresentationFramework, PresentationCore, WindowsBase
Add-Type -AssemblyName System.IO.Compression.FileSystem
$exe = $env:ZUI_UPDATE_EXE
$package = $env:ZUI_UPDATE_PACKAGE
$stage = Split-Path -LiteralPath $package
$appDir = Split-Path -LiteralPath $exe
$portable = $env:ZUI_UPDATE_MODE -eq 'portable'
$ready = Join-Path $stage 'started.flag'
$readyToken = [guid]::NewGuid().ToString('N')
$ru = $env:ZUI_UPDATE_LANG -eq 'ru'
$light = $env:ZUI_UPDATE_THEME -eq 'light'
if ($env:ZUI_UPDATE_THEME -eq 'system') {
    $personalize = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'
    $pref = Get-ItemPropertyValue -LiteralPath $personalize -Name AppsUseLightTheme -ErrorAction SilentlyContinue
    $light = $pref -eq 1
}
$title = if ($ru) { 'Установка обновления ZUI' } else { 'Installing the ZUI update' }
$waitText = if ($ru) { 'Дожидаемся завершения ZUI…' } else { 'Waiting for ZUI to close…' }
$applyText = if ($ru) { 'Заменяем файлы приложения…' } else { 'Replacing application files…' }
$restartText = if ($ru) { 'Запускаем новую версию…' } else { 'Starting the new version…' }
$rollbackText = if ($ru) { 'Восстанавливаем предыдущую версию…' } else { 'Restoring the previous version…' }

$surface = if ($env:ZUI_UPDATE_THEME -eq 'oled') { '#070605' } elseif ($light) { '#F8F3ED' } else { '#211E1B' }
$panel = if ($env:ZUI_UPDATE_THEME -eq 'oled') { '#16130F' } elseif ($light) { '#FFFCF8' } else { '#2C2621' }
$ink = if ($light) { '#211B18' } else { '#F5EAE1' }
$muted = if ($light) { '#5E514A' } else { '#CFBFB2' }
$script:canClose = $false
$window = New-Object Windows.Window
$window.Title = $title
$window.Width = 468
$window.SizeToContent = 'Height'
$window.WindowStyle = 'None'
$window.ResizeMode = 'NoResize'
$window.WindowStartupLocation = 'CenterScreen'
$window.AllowsTransparency = $true
$window.Background = 'Transparent'
$window.Add_Closing({ if (!$script:canClose) { $_.Cancel = $true } })
$border = New-Object Windows.Controls.Border
$border.Background = $surface
$border.BorderBrush = $panel
$border.BorderThickness = 1
$border.CornerRadius = 20
$border.Padding = 24
$stack = New-Object Windows.Controls.StackPanel
$heading = New-Object Windows.Controls.TextBlock
$heading.Text = $title
$heading.FontFamily = 'Segoe UI'
$heading.FontWeight = 'SemiBold'
$heading.FontSize = 22
$heading.Foreground = $ink
$heading.Margin = '0,0,0,10'
$status = New-Object Windows.Controls.TextBlock
$status.Foreground = $muted
$status.FontSize = 14
$status.TextWrapping = 'Wrap'
$status.Text = $waitText
$bar = New-Object Windows.Controls.ProgressBar
$bar.IsIndeterminate = $true
$bar.Foreground = '#FF8860'
$bar.Background = $panel
$bar.Height = 8
$bar.Margin = '0,16,0,0'
[void]$stack.Children.Add($heading)
[void]$stack.Children.Add($status)
[void]$stack.Children.Add($bar)
$border.Child = $stack
$window.Content = $border
$window.Show()
[IO.File]::WriteAllText((Join-Path $stage "helper-ready.flag"), "")

function Update-Window($text) {
    $status.Text = $text
    [void]$window.Dispatcher.Invoke([Action]{}, [Windows.Threading.DispatcherPriority]::Background)
}

function Wait-ProcessWithUi($process, [int]$seconds, $text) {
    $deadline = [DateTime]::UtcNow.AddSeconds($seconds)
    while (!$process.HasExited) {
        if ([DateTime]::UtcNow -gt $deadline) { return $false }
        Update-Window $text
        Start-Sleep -Milliseconds 85
        $process.Refresh()
    }
    return $true
}

function Expand-Portable($destination) {
    $archive = [IO.Compression.ZipFile]::OpenRead($package)
    try {
        $total = 0L
        $seen = New-Object 'System.Collections.Generic.HashSet[string]' ([StringComparer]::OrdinalIgnoreCase)
        foreach ($entry in $archive.Entries) {
            $relative = $entry.FullName.Replace([char]92, [char]47)
            if ($relative -ine 'ZUI.exe' -and $relative -notlike 'resources/*') { continue }
            $parts = $relative.TrimEnd('/').Split('/')
            foreach ($part in $parts) {
                if ($part -in @('', '.', '..') -or $part -match '[\x00-\x1f:<>|?*"]|[ .]$' -or
                    $part -match '^(CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])(?:[.]|$)') { throw 'Invalid archive path.' }
            }
            if ($relative.EndsWith('/')) { continue }
            if (!$seen.Add($relative)) { throw 'Duplicate archive entry.' }
            $total += $entry.Length
            if ($total -gt 536870912 -or $seen.Count -gt 2500) { throw 'Update archive is too large.' }
            $target = Join-Path $destination $relative
            [void][IO.Directory]::CreateDirectory((Split-Path -LiteralPath $target))
            [IO.Compression.ZipFileExtensions]::ExtractToFile($entry, $target)
            Update-Window $applyText
        }
    } finally { $archive.Dispose() }
    foreach ($required in @('ZUI.exe','resources/zapret2/exe/winws2.exe','resources/zapret/flowseal/1.10.4/bin/winws.exe')) {
        if (!(Test-Path -LiteralPath (Join-Path $destination $required) -PathType Leaf)) { throw "Missing package file: $required" }
    }
}

function Start-Zui($checkReady) {
    if ($checkReady) {
        $env:ZUI_UPDATE_READY_PATH = $ready
        $env:ZUI_UPDATE_READY_TOKEN = $readyToken
    }
    try { return Start-Process -FilePath $exe -WorkingDirectory $appDir -PassThru }
    finally {
        Remove-Item Env:ZUI_UPDATE_READY_PATH,Env:ZUI_UPDATE_READY_TOKEN -ErrorAction SilentlyContinue
    }
}

$backup = Join-Path $stage 'backup'
$resources = Join-Path $appDir 'resources'
$exeBackup = Join-Path $backup 'ZUI.exe'
$resBackup = Join-Path $backup 'resources'
$exeMoved = $false
$resMoved = $false
$installedBackupReady = $false
$parentExited = $false
$started = $null
$lockedPackage = $null
$keepStage = $false
$applyStarted = $false
try {
    $parent = Get-Process -Id ([int]$env:ZUI_UPDATE_PARENT) -ErrorAction SilentlyContinue
    if ($parent -and !(Wait-ProcessWithUi $parent 25 $waitText)) { throw 'ZUI did not close.' }
    $parentExited = $true
    Update-Window $applyText
    $lockedPackage = [IO.File]::Open($package, 'Open', 'Read', 'Read')
    $digest = (Get-FileHash -InputStream $lockedPackage -Algorithm SHA256).Hash
    if ($digest -ine $env:ZUI_UPDATE_DIGEST) { throw 'The downloaded package failed SHA-256 validation.' }
    [void][IO.Directory]::CreateDirectory($backup)
    if ($portable) {
        $next = Join-Path $stage 'next'
        Expand-Portable $next
        $oldResources = Get-Item -LiteralPath $resources -ErrorAction SilentlyContinue
        if ($oldResources -and ($oldResources.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
            throw 'Portable resources may not be a directory link.'
        }
        Move-Item -LiteralPath $exe -Destination $exeBackup
        $exeMoved = $true
        if (Test-Path -LiteralPath $resources) {
            Move-Item -LiteralPath $resources -Destination $resBackup
            $resMoved = $true
            Get-ChildItem -LiteralPath $resBackup -Filter '*-user.txt' -Recurse -File |
                Where-Object { !($_.Attributes -band [IO.FileAttributes]::ReparsePoint) } |
                ForEach-Object {
                    $rel = $_.FullName.Substring($resBackup.Length + 1)
                    $target = Join-Path (Join-Path $next 'resources') $rel
                    if (Test-Path -LiteralPath $target -PathType Leaf) { Copy-Item -LiteralPath $_.FullName -Destination $target -Force }
                }
        }
        Move-Item -LiteralPath (Join-Path $next 'ZUI.exe') -Destination $exe
        Move-Item -LiteralPath (Join-Path $next 'resources') -Destination $resources
    } else {
        Copy-Item -LiteralPath $exe -Destination $exeBackup
        if (Test-Path -LiteralPath $resources) { Copy-Item -LiteralPath $resources -Destination $resBackup -Recurse }
        $installedBackupReady = $true
        $applyStarted = $true
        $setup = Start-Process -FilePath $package -ArgumentList ("/S /P /UPDATE /D=" + $appDir) -PassThru
        while (!$setup.HasExited) {
            Update-Window $applyText
            Start-Sleep -Milliseconds 85
            $setup.Refresh()
        }
        if ($setup.ExitCode -ne 0) { throw "Installer exit code: $($setup.ExitCode)" }
    }

    Update-Window $restartText
    $started = Start-Zui $true
    $deadline = [DateTime]::UtcNow.AddSeconds(25)
    do {
        Update-Window $restartText
        if ((Test-Path -LiteralPath $ready) -and ([IO.File]::ReadAllText($ready) -eq $readyToken)) { break }
        $started.Refresh()
        if ($started.HasExited -or [DateTime]::UtcNow -gt $deadline) { throw 'The updated ZUI did not finish starting.' }
        Start-Sleep -Milliseconds 85
    } while ($true)
} catch {
    $failure = $_.Exception.Message
    Update-Window $rollbackText
    try {
        if ($started -and !$started.HasExited) {
            [void]$started.CloseMainWindow()
            if (!(Wait-ProcessWithUi $started 10 $rollbackText)) { throw 'Could not close the updated ZUI.' }
        }
        if ($exeMoved -or ($applyStarted -and $installedBackupReady)) {
            if (Test-Path -LiteralPath $exe) { Remove-Item -LiteralPath $exe -Force }
            if ($portable) { Move-Item -LiteralPath $exeBackup -Destination $exe }
            else { Copy-Item -LiteralPath $exeBackup -Destination $exe -Force }
        }
        if ($resMoved -or ($applyStarted -and $installedBackupReady)) {
            if (Test-Path -LiteralPath $resources) { Remove-Item -LiteralPath $resources -Recurse -Force }
            if (Test-Path -LiteralPath $resBackup) {
                if ($portable) { Move-Item -LiteralPath $resBackup -Destination $resources }
                else { Copy-Item -LiteralPath $resBackup -Destination $resources -Recurse }
            }
        }
        if ($parentExited -and (Test-Path -LiteralPath $exe)) { [void](Start-Zui $false) }
    } catch {
        $keepStage = $true
        $failure += [Environment]::NewLine + $_.Exception.Message + [Environment]::NewLine + $backup
    }
    $bar.Visibility = 'Collapsed'
    Update-Window $failure
    $close = New-Object Windows.Controls.Button
    $close.Content = if ($ru) { 'Закрыть' } else { 'Close' }
    $close.Margin = '0,14,0,0'
    $close.Padding = '14,7'
    $close.HorizontalAlignment = 'Right'
    $close.Add_Click({ $script:canClose = $true; $window.Close() })
    [void]$stack.Children.Add($close)
    $script:canClose = $true
    $window.Add_Closed({ $window.Dispatcher.InvokeShutdown() })
    [Windows.Threading.Dispatcher]::Run()
} finally {
    $script:canClose = $true
    $window.Close()
    if ($lockedPackage) { $lockedPackage.Dispose() }
    if (!$keepStage) { Remove-Item -LiteralPath $stage -Recurse -Force -ErrorAction SilentlyContinue }
}

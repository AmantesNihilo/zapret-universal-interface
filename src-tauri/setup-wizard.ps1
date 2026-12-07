$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName PresentationFramework, System.Windows.Forms

$ru = [Globalization.CultureInfo]::CurrentUICulture.TwoLetterISOLanguageName -eq 'ru'
$copy = if ($ru) {
    @{
        Title = 'Установка ZUI'; Intro = 'Выберите, где будет установлено приложение.'
        Folder = 'Папка установки'; Browse = 'Обзор'; Shortcut = 'Создать ярлык на рабочем столе'
        Cancel = 'Отмена'; Install = 'Установить'; Close = 'Закрыть'; Retry = 'Повторить'
        Installing = 'Устанавливаем ZUI'; Wait = 'Подождите, пока установка завершится.'; Busy = 'Установка…'
        Complete = 'ZUI готов к работе'; Installed = 'Приложение установлено в выбранную папку.'
        Open = 'Открыть ZUI'; Invalid = 'Укажите полную папку установки на локальном диске.'
        Occupied = 'В этой папке уже есть файлы. Выберите пустую папку или папку установленного ZUI.'
        Running = 'Закройте ZUI из этой папки и повторите установку.'
        Failed = 'Не удалось завершить установку. Проверьте доступ к выбранной папке.'
        StartFailed = 'Не удалось открыть ZUI. Попробуйте запустить его из меню «Пуск».'
    }
} else {
    @{
        Title = 'Install ZUI'; Intro = 'Choose where to install the application.'
        Folder = 'Installation folder'; Browse = 'Browse'; Shortcut = 'Create a desktop shortcut'
        Cancel = 'Cancel'; Install = 'Install'; Close = 'Close'; Retry = 'Retry'
        Installing = 'Installing ZUI'; Wait = 'Please wait for installation to finish.'; Busy = 'Installing…'
        Complete = 'ZUI is ready'; Installed = 'The application was installed in the selected folder.'
        Open = 'Open ZUI'; Invalid = 'Enter a full installation path on a local drive.'
        Occupied = 'This folder contains files. Select an empty folder or an existing ZUI installation.'
        Running = 'Close ZUI from this folder and try again.'
        Failed = 'Setup could not finish. Check that the installation folder is writable.'
        StartFailed = 'Could not open ZUI. Try starting it from the Start menu.'
    }
}

[xml]$layout = @'
<Window xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation"
        xmlns:x="http://schemas.microsoft.com/winfx/2006/xaml"
        Width="576" Height="418" WindowStartupLocation="CenterScreen"
        WindowStyle="None" ResizeMode="NoResize" AllowsTransparency="True"
        Background="Transparent" Foreground="#F7EBE2" FontFamily="Segoe UI" FontSize="14"
        UseLayoutRounding="True" TextOptions.TextFormattingMode="Display">
    <Window.Resources>
        <Style TargetType="Button">
            <Setter Property="Foreground" Value="#F7EBE2"/>
            <Setter Property="Background" Value="#3D332B"/>
            <Setter Property="BorderBrush" Value="Transparent"/>
            <Setter Property="BorderThickness" Value="1"/>
            <Setter Property="Padding" Value="19,0"/>
            <Setter Property="FontWeight" Value="SemiBold"/>
            <Setter Property="Height" Value="42"/>
            <Setter Property="Cursor" Value="Hand"/>
            <Setter Property="Template">
                <Setter.Value>
                    <ControlTemplate TargetType="Button">
                        <Border x:Name="Plate" CornerRadius="18" Background="{TemplateBinding Background}"
                                BorderBrush="{TemplateBinding BorderBrush}" BorderThickness="{TemplateBinding BorderThickness}"
                                Padding="{TemplateBinding Padding}">
                            <ContentPresenter HorizontalAlignment="Center" VerticalAlignment="Center" RecognizesAccessKey="True"/>
                        </Border>
                        <ControlTemplate.Triggers>
                            <Trigger Property="IsMouseOver" Value="True"><Setter TargetName="Plate" Property="Opacity" Value=".83"/></Trigger>
                            <Trigger Property="IsPressed" Value="True"><Setter TargetName="Plate" Property="Opacity" Value=".67"/></Trigger>
                            <Trigger Property="IsKeyboardFocused" Value="True"><Setter TargetName="Plate" Property="BorderBrush" Value="#F7EBE2"/></Trigger>
                            <Trigger Property="IsEnabled" Value="False"><Setter TargetName="Plate" Property="Opacity" Value=".35"/></Trigger>
                        </ControlTemplate.Triggers>
                    </ControlTemplate>
                </Setter.Value>
            </Setter>
        </Style>
        <Style TargetType="TextBox">
            <Setter Property="Foreground" Value="#F7EBE2"/>
            <Setter Property="CaretBrush" Value="#F7EBE2"/>
            <Setter Property="SelectionBrush" Value="#A7543F"/>
            <Setter Property="Template">
                <Setter.Value>
                    <ControlTemplate TargetType="TextBox">
                        <Border x:Name="Field" Background="#302822" BorderBrush="#59483B" BorderThickness="1" CornerRadius="13" Padding="13,0">
                            <ScrollViewer x:Name="PART_ContentHost" VerticalAlignment="Center"/>
                        </Border>
                        <ControlTemplate.Triggers>
                            <Trigger Property="IsKeyboardFocusWithin" Value="True"><Setter TargetName="Field" Property="BorderBrush" Value="#FF906F"/></Trigger>
                        </ControlTemplate.Triggers>
                    </ControlTemplate>
                </Setter.Value>
            </Setter>
        </Style>
        <Style TargetType="CheckBox">
            <Setter Property="Foreground" Value="#F7EBE2"/>
            <Setter Property="Cursor" Value="Hand"/>
            <Setter Property="Template">
                <Setter.Value>
                    <ControlTemplate TargetType="CheckBox">
                        <StackPanel Orientation="Horizontal" Background="Transparent">
                            <Border x:Name="Box" Width="22" Height="22" CornerRadius="6" BorderBrush="#8A7160" BorderThickness="1" Background="#302822">
                                <Path x:Name="Mark" Visibility="Collapsed" Stroke="#271811" StrokeThickness="2" StrokeLineJoin="Round"
                                      Data="M0,5 L4,9 L11,1" HorizontalAlignment="Center" VerticalAlignment="Center"/>
                            </Border>
                            <ContentPresenter Margin="10,0,0,0" VerticalAlignment="Center" RecognizesAccessKey="True"/>
                        </StackPanel>
                        <ControlTemplate.Triggers>
                            <Trigger Property="IsMouseOver" Value="True"><Setter TargetName="Box" Property="BorderBrush" Value="#FF906F"/></Trigger>
                            <Trigger Property="IsChecked" Value="True">
                                <Setter TargetName="Box" Property="Background" Value="#FF906F"/>
                                <Setter TargetName="Box" Property="BorderBrush" Value="#FF906F"/>
                                <Setter TargetName="Mark" Property="Visibility" Value="Visible"/>
                            </Trigger>
                            <Trigger Property="IsKeyboardFocused" Value="True"><Setter TargetName="Box" Property="BorderBrush" Value="#F7EBE2"/></Trigger>
                        </ControlTemplate.Triggers>
                    </ControlTemplate>
                </Setter.Value>
            </Setter>
        </Style>
    </Window.Resources>
    <Border Background="#211C18" BorderBrush="#574439" BorderThickness="1" CornerRadius="25">
        <Grid Margin="26,21,26,23">
            <Grid.RowDefinitions>
                <RowDefinition Height="50"/>
                <RowDefinition Height="*"/>
                <RowDefinition Height="60"/>
            </Grid.RowDefinitions>
            <Border x:Name="TitleBar" Background="Transparent">
                <Grid>
                    <StackPanel Orientation="Horizontal" VerticalAlignment="Center">
                        <Image x:Name="Logo" Width="43" Height="43"/>
                        <TextBlock Text="ZUI" Margin="11,0,0,0" VerticalAlignment="Center" FontSize="20" FontWeight="Bold"/>
                        <Border Margin="10,0,0,0" Padding="9,3" VerticalAlignment="Center" CornerRadius="9" Background="#392B23">
                            <TextBlock x:Name="Version" Foreground="#FFB59A" FontSize="12" FontWeight="SemiBold"/>
                        </Border>
                    </StackPanel>
                    <Button x:Name="CloseButton" HorizontalAlignment="Right" VerticalAlignment="Center"
                            Width="36" Height="36" Padding="0" Background="#302822">
                        <Path Data="M0,0 L9,9 M9,0 L0,9" Stroke="#F7EBE2" StrokeThickness="1.5" StrokeStartLineCap="Round" StrokeEndLineCap="Round"/>
                    </Button>
                </Grid>
            </Border>
            <StackPanel Grid.Row="1" Margin="0,20,0,0">
                <TextBlock x:Name="Heading" FontWeight="Bold" FontSize="30"/>
                <TextBlock x:Name="Intro" Foreground="#CDBCAF" Margin="0,5,0,0" TextWrapping="Wrap"/>
                <StackPanel x:Name="Options" Margin="0,23,0,0">
                    <TextBlock x:Name="FolderLabel" Foreground="#E8D7CA" FontWeight="SemiBold"/>
                    <Grid Margin="0,8,0,0">
                        <Grid.ColumnDefinitions><ColumnDefinition Width="*"/><ColumnDefinition Width="Auto"/></Grid.ColumnDefinitions>
                        <TextBox x:Name="Folder" Height="42" Margin="0,0,8,0" MaxLength="240"/>
                        <Button x:Name="Browse" Grid.Column="1"/>
                    </Grid>
                    <CheckBox x:Name="Shortcut" Margin="0,16,0,0" HorizontalAlignment="Left"/>
                </StackPanel>
                <Border x:Name="ProgressArea" Visibility="Collapsed" Margin="0,32,0,0" Background="#3D3027" Height="8" CornerRadius="4">
                    <Border.Clip>
                        <RectangleGeometry Rect="0,0,522,8" RadiusX="4" RadiusY="4"/>
                    </Border.Clip>
                    <Border Width="112" HorizontalAlignment="Left" Background="#FF906F" CornerRadius="4">
                        <Border.RenderTransform><TranslateTransform x:Name="ProgressSlide" X="-112"/></Border.RenderTransform>
                    </Border>
                </Border>
                <TextBlock x:Name="Feedback" Foreground="#FFBCAB" Margin="0,12,0,0" TextWrapping="Wrap"/>
            </StackPanel>
            <Border Grid.Row="2" BorderThickness="0,1,0,0" BorderBrush="#47392F">
                <StackPanel Orientation="Horizontal" HorizontalAlignment="Right" VerticalAlignment="Bottom">
                    <Button x:Name="Cancel" Margin="0,0,8,0"/>
                    <Button x:Name="Primary" MinWidth="136" Background="#FF906F" Foreground="#24150F" IsDefault="True"/>
                </StackPanel>
            </Border>
        </Grid>
    </Border>
</Window>
'@

$window = [Windows.Markup.XamlReader]::Load([Xml.XmlNodeReader]::new($layout))
foreach ($name in 'TitleBar','Logo','Version','CloseButton','Heading','Intro','Options','FolderLabel','Folder','Browse','Shortcut','ProgressArea','ProgressSlide','Feedback','Cancel','Primary') {
    Set-Variable -Name $name -Value $window.FindName($name)
}
$window.Title = $copy.Title
$logo.Source = [Windows.Media.Imaging.BitmapImage]::new([Uri]::new((Join-Path $PSScriptRoot 'zui.png')))
$window.Icon = $logo.Source
$version.Text = $env:ZUI_SETUP_VERSION
$heading.Text = $copy.Title
$intro.Text = $copy.Intro
$folderLabel.Text = $copy.Folder
$folder.Text = $env:ZUI_SETUP_DIR
[Windows.Automation.AutomationProperties]::SetName($folder, $copy.Folder)
[Windows.Automation.AutomationProperties]::SetName($closeButton, $copy.Close)
[Windows.Automation.AutomationProperties]::SetName($progressArea, $copy.Installing)
$closeButton.ToolTip = $copy.Close
$browse.Content = $copy.Browse
$shortcut.Content = $copy.Shortcut
$cancel.Content = $copy.Cancel
$primary.Content = $copy.Install

$state = @{ Process = $null; Destination = $null; Finished = $false }
$timer = [Windows.Threading.DispatcherTimer]::new()
$timer.Interval = [TimeSpan]::FromMilliseconds(100)
$slide = [Windows.Media.Animation.DoubleAnimation]::new(-112, 522, [Windows.Duration]::new([TimeSpan]::FromSeconds(1.45)))
$slide.RepeatBehavior = [Windows.Media.Animation.RepeatBehavior]::Forever

function Show-Options {
    $options.Visibility = 'Visible'
    $heading.Text = $copy.Title
    $intro.Text = $copy.Intro
    $primary.Content = $copy.Retry
}

$titleBar.Add_MouseLeftButtonDown({
    if ($_.ButtonState -eq 'Pressed' -and -not $closeButton.IsMouseOver) { $window.DragMove() }
})
$window.Add_Closing({ if ($null -ne $state.Process) { $_.Cancel = $true } })
$window.Add_PreviewKeyDown({
    if ($_.Key -eq 'Escape' -and $null -eq $state.Process) {
        $_.Handled = $true
        $window.Close()
    }
})
$cancel.Add_Click({ $window.Close() })
$closeButton.Add_Click({ $window.Close() })
$browse.Add_Click({
    $picker = [Windows.Forms.FolderBrowserDialog]::new()
    $owner = [Windows.Forms.NativeWindow]::new()
    $owner.AssignHandle([Windows.Interop.WindowInteropHelper]::new($window).Handle)
    try {
        $picker.Description = $copy.Folder
        $picker.ShowNewFolderButton = $true
        $picker.SelectedPath = $folder.Text
        if ($picker.ShowDialog($owner) -eq 'OK') {
            if ([IO.Path]::GetFileName($picker.SelectedPath.TrimEnd('\')) -ieq 'ZUI' -or
                [IO.File]::Exists([IO.Path]::Combine($picker.SelectedPath, 'uninstall.exe'))) {
                $folder.Text = $picker.SelectedPath
            } else {
                $folder.Text = [IO.Path]::Combine($picker.SelectedPath, 'ZUI')
            }
        }
    } finally {
        $owner.ReleaseHandle()
        $picker.Dispose()
    }
})

$timer.Add_Tick({
    if (-not $state.Process.HasExited) { return }
    $timer.Stop()
    $code = $state.Process.ExitCode
    $state.Process.Dispose()
    $state.Process = $null
    $progressSlide.BeginAnimation([Windows.Media.TranslateTransform]::XProperty, $null)
    $progressArea.Visibility = 'Collapsed'
    $primary.IsEnabled = $true
    $cancel.IsEnabled = $true
    $closeButton.IsEnabled = $true

    if ($code -eq 0 -and [IO.File]::Exists((Join-Path $state.Destination $env:ZUI_SETUP_BINARY))) {
        $state.Finished = $true
        $heading.Text = $copy.Complete
        $intro.Text = $copy.Installed
        $cancel.Content = $copy.Close
        $primary.Content = $copy.Open
    } else {
        Show-Options
        $feedback.Text = if ($code -eq 2) { $copy.Running } else { $copy.Failed }
    }
    [void]$primary.Focus()
})

$primary.Add_Click({
    if ($state.Finished) {
        try {
            $app = Join-Path $state.Destination $env:ZUI_SETUP_BINARY
            Start-Process -FilePath $app -WorkingDirectory $state.Destination
            $window.Close()
        } catch {
            $feedback.Text = $copy.StartFailed
        }
        return
    }

    $feedback.Text = ''
    try {
        $inputPath = $folder.Text.Trim()
        if ($inputPath -notmatch '^[A-Za-z]:\\[^\\]' -or $inputPath -match '[*?]' -or $inputPath.IndexOfAny([IO.Path]::GetInvalidPathChars()) -ge 0) {
            throw [ArgumentException]::new()
        }
        $target = [IO.Path]::GetFullPath($inputPath).TrimEnd('\')
        if ($target -eq [IO.Path]::GetPathRoot($target).TrimEnd('\') -or $target.Substring(2).Contains(':') -or [IO.File]::Exists($target)) {
            throw [ArgumentException]::new()
        }
    } catch {
        $feedback.Text = $copy.Invalid
        return
    }

    try {
        $installed = [IO.File]::Exists((Join-Path $target 'uninstall.exe')) -and [IO.File]::Exists((Join-Path $target $env:ZUI_SETUP_BINARY))
        $hasFiles = [IO.Directory]::Exists($target) -and
            ([IO.Directory]::EnumerateFileSystemEntries($target) | Select-Object -First 1)
        if ($hasFiles -and -not $installed) {
            $feedback.Text = $copy.Occupied
            return
        }
        # NSIS requires /D= to be the last option and its value to be unquoted.
        $arguments = '/S /P'
        if ($installed) { $arguments += ' /UPDATE' }
        if ($shortcut.IsChecked) { $arguments += ' /ZUI-DESKTOP' }
        $arguments += " /D=$target"
        $start = [Diagnostics.ProcessStartInfo]::new($env:ZUI_SETUP_EXE, $arguments)
        $start.UseShellExecute = $false
        $state.Destination = $target
        $state.Process = [Diagnostics.Process]::Start($start)
    } catch {
        $feedback.Text = $copy.Failed
        return
    }

    $options.Visibility = 'Collapsed'
    $heading.Text = $copy.Installing
    $intro.Text = $copy.Wait
    $primary.Content = $copy.Busy
    $primary.IsEnabled = $false
    $cancel.IsEnabled = $false
    $closeButton.IsEnabled = $false
    $progressArea.Visibility = 'Visible'
    if ([Windows.SystemParameters]::ClientAreaAnimation) {
        $progressSlide.BeginAnimation([Windows.Media.TranslateTransform]::XProperty, $slide)
    } else {
        $progressSlide.X = 0
    }
    $timer.Start()
})

[void]$window.ShowDialog()
if ($state.Finished) { exit 0 }
exit 1

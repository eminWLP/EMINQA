# EminQA Native Windows UI Automation Adapter (zero external dependencies)
# Uses Microsoft System.Windows.Automation (built into Windows 11 .NET Framework).
# IMPORTANT: Runs via UIA InvokePattern/ValuePattern so it does NOT hijack the user's mouse cursor!
param(
  [Parameter(Mandatory = $true)][string]$ScenarioFile,
  [Parameter(Mandatory = $true)][string]$OutDir
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Drawing, System.Windows.Forms

New-Item -ItemType Directory -Force $OutDir | Out-Null
$shotsDir = Join-Path $OutDir 'screenshots'
New-Item -ItemType Directory -Force $shotsDir | Out-Null

$scenario = Get-Content -Path $ScenarioFile -Raw -Encoding UTF8 | ConvertFrom-Json
$startedAt = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
$swTotal = [System.Diagnostics.Stopwatch]::StartNew()

function Find-WindowByPid([int]$TargetPid, [int]$TimeoutMs = 8000) {
  $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
  while ((Get-Date) -lt $deadline) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
      [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $TargetPid
    )
    $win = [System.Windows.Automation.AutomationElement]::RootElement.FindFirst(
      [System.Windows.Automation.TreeScope]::Children, $cond
    )
    if ($null -ne $win) { return $win }
    Start-Sleep -Milliseconds 120
  }
  return $null
}

function Find-ElementByName([System.Windows.Automation.AutomationElement]$Win, [string]$Name) {
  $cond = New-Object System.Windows.Automation.PropertyCondition(
    [System.Windows.Automation.AutomationElement]::NameProperty, $Name
  )
  $el = $Win.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
  if ($null -ne $el) { return $el }
  $condId = New-Object System.Windows.Automation.PropertyCondition(
    [System.Windows.Automation.AutomationElement]::AutomationIdProperty, $Name
  )
  return $Win.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $condId)
}

function Capture-WindowScreenshot([System.Windows.Automation.AutomationElement]$Win, [string]$Path) {
  $rect = $Win.Current.BoundingRectangle
  $w = [int][Math]::Max(1, $rect.Width)
  $h = [int][Math]::Max(1, $rect.Height)
  $bmp = New-Object System.Drawing.Bitmap($w, $h)
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.CopyFromScreen([int]$rect.Left, [int]$rect.Top, 0, 0, (New-Object System.Drawing.Size($w, $h)))
  $bmp.Save($Path, [System.Drawing.Imaging.ImageFormat]::Png)
  $g.Dispose()
  $bmp.Dispose()
}

$results = @()

foreach ($tc in $scenario.cases) {
  $swCase = [System.Diagnostics.Stopwatch]::StartNew()
  $failures = @()
  $proc = $null
  $peakRamBytes = 0L
  $shotRel = $null

  try {
    $dataFile = $null
    if ($tc.data_file) {
      $dataFile = Join-Path $OutDir $tc.data_file
      if (Test-Path $dataFile) { Remove-Item $dataFile -Force }
    }

    $argList = @($tc.args) | ForEach-Object {
      $_ -replace '\{\{DATA_FILE\}\}', ($dataFile -replace '\\', '\\')
    }
    $proc = Start-Process -FilePath $tc.command -ArgumentList $argList -PassThru -WindowStyle Normal
    $win = Find-WindowByPid -TargetPid $proc.Id -TimeoutMs 8000
    if ($null -eq $win) {
      $failures += "Uygulama penceresi bulunamadi (PID=$($proc.Id))"
    } elseif ($win.Current.ProcessId -ne $proc.Id) {
      $failures += "UIA pencere PID uyusmazligi: beklenen=$($proc.Id), gercek=$($win.Current.ProcessId)"
    } else {
      $proc.Refresh()
      $peakRamBytes = [Math]::Max($peakRamBytes, $proc.WorkingSet64)

      foreach ($step in $tc.steps) {
        if ($step.action -eq 'set_value') {
          $el = Find-ElementByName $win $step.target
          if ($null -eq $el) { $failures += "Oge bulunamadi: $($step.target)"; break }
          $vp = $el.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern)
          $vp.SetValue([string]$step.value)
        } elseif ($step.action -eq 'invoke') {
          $el = Find-ElementByName $win $step.target
          if ($null -eq $el) { $failures += "Buton bulunamadi: $($step.target)"; break }
          $ip = $el.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern)
          $ip.Invoke()
          Start-Sleep -Milliseconds 150
        } elseif ($step.action -eq 'assert_name_contains') {
          $el = Find-ElementByName $win $step.target
          if ($null -eq $el) {
            $failures += "Oge bulunamadi: $($step.target)"
          } else {
            $actual = [string]$el.Current.Name
            if ($actual -notlike "*$($step.contains)*") {
              $failures += "Beklenen metin yok ($($step.target)): beklenen='$($step.contains)', gercek='$actual'"
            }
          }
        } elseif ($step.action -eq 'assert_file_exists') {
          if (-not $dataFile -or -not (Test-Path $dataFile)) {
            $failures += "Beklenen veri dosyasi olusturulmamis: $($tc.data_file)"
          } elseif ($step.contains) {
            $txt = Get-Content -Path $dataFile -Raw -Encoding UTF8
            if ($txt -notlike "*$($step.contains)*") {
              $failures += "Veri dosyasi icerigi uyusmuyor: beklenen='$($step.contains)', gercek='$txt'"
            }
          }
        } elseif ($step.action -eq 'check_not_hung') {
          $proc.Refresh()
          if (-not $proc.Responding) {
            $failures += "Uygulama yanit vermiyor (donma tespit edildi)"
          }
        }
        $proc.Refresh()
        $peakRamBytes = [Math]::Max($peakRamBytes, $proc.WorkingSet64)
      }

      $shotRel = "screenshots/$($tc.id).png"
      try {
        Capture-WindowScreenshot -Win $win -Path (Join-Path $OutDir $shotRel)
      } catch {
        $shotRel = $null
      }
    }
  } catch {
    $failures += $_.Exception.Message
  } finally {
    if ($null -ne $proc -and -not $proc.HasExited) {
      Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
    }
  }

  $swCase.Stop()
  $results += [PSCustomObject]@{
    id = $tc.id
    title = $tc.title
    status = if ($failures.Count -eq 0) { 'PASS' } else { 'FAIL' }
    method = 'windows_uia_pattern'
    duration_ms = $swCase.ElapsedMilliseconds
    peak_ram_bytes = $peakRamBytes
    failures = $failures
    screenshot = $shotRel
  }
}

$swTotal.Stop()
$report = [PSCustomObject]@{
  schema_version = '1.0.0'
  mode = 'desktop_uia'
  name = $scenario.name
  started_at = $startedAt
  finished_at = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
  duration_ms = $swTotal.ElapsedMilliseconds
  model_used = 'none (deterministic Windows UI Automation)'
  input_method_note = 'Islemler Windows UI Automation (InvokePattern/ValuePattern) ile yapildi; fiziksel fare imleci ele gecirilmedi.'
  cases = $results
}

$reportPath = Join-Path $OutDir 'desktop-report.json'
$report | ConvertTo-Json -Depth 8 | Set-Content -Path $reportPath -Encoding UTF8
$failed = ($results | Where-Object { $_.status -eq 'FAIL' }).Count
[PSCustomObject]@{ ok = ($failed -eq 0); total = $results.Count; failed = $failed; duration_ms = $swTotal.ElapsedMilliseconds } | ConvertTo-Json -Compress
if ($failed -gt 0) { exit 1 }

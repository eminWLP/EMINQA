param(
  [Parameter(Mandatory = $true)][int]$ProcessId,
  [Parameter(Mandatory = $true)][string]$OutFile,
  [int]$MaxElements = 600
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes

function Protect-ActionName([string]$Value) {
  if ([string]::IsNullOrWhiteSpace($Value)) { return '' }
  $clean = $Value.Trim()
  if ($clean.Length -gt 80 -or $clean -match '(?i)[\w.+-]+@[\w.-]+\.[a-z]{2,}' -or
      $clean -match '(?<!\d)(?:\+?\d[\d\s().-]{7,}\d)(?!\d)' -or
      $clean -match '\b\d{6,}\b') { return '[redacted]' }
  return $clean
}

function Protect-Identifier([string]$Value) {
  if ([string]::IsNullOrWhiteSpace($Value)) { return '' }
  if ($Value.Length -gt 128 -or $Value -notmatch '^[A-Za-z0-9_.-]+$') { return '[redacted]' }
  return $Value
}

$process = Get-Process -Id $ProcessId -ErrorAction Stop
$condition = New-Object System.Windows.Automation.PropertyCondition(
  [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $ProcessId
)
$window = [System.Windows.Automation.AutomationElement]::RootElement.FindFirst(
  [System.Windows.Automation.TreeScope]::Children, $condition
)
if ($null -eq $window) { throw "No top-level UI Automation window found for PID $ProcessId" }

$elements = $window.FindAll(
  [System.Windows.Automation.TreeScope]::Descendants,
  [System.Windows.Automation.Condition]::TrueCondition
)
$controls = [System.Collections.Generic.List[object]]::new()
$patternNames = @('Invoke', 'Value', 'RangeValue', 'SelectionItem', 'ExpandCollapse', 'Toggle', 'ScrollItem')
$actionTypes = @('Button', 'Hyperlink', 'TabItem', 'MenuItem', 'CheckBox', 'RadioButton')
$take = [Math]::Min($elements.Count, $MaxElements)

for ($i = 0; $i -lt $take; $i++) {
  $element = $elements.Item($i)
  try {
    if ($element.Current.ProcessId -ne $ProcessId) { continue }
    $type = $element.Current.ControlType.ProgrammaticName -replace '^ControlType\.', ''
    $className = Protect-Identifier $element.Current.ClassName
    $roleHint = switch -Regex ($className) {
      '(?i)\.BUTTON\.' { 'Button'; break }
      '(?i)\.EDIT\.' { 'Edit'; break }
      '(?i)\.STATIC\.' { 'StaticText'; break }
      default { '' }
    }
    $patterns = @()
    foreach ($patternName in $patternNames) {
      $patternType = switch ($patternName) {
        'Invoke' { [System.Windows.Automation.InvokePattern]::Pattern }
        'Value' { [System.Windows.Automation.ValuePattern]::Pattern }
        'RangeValue' { [System.Windows.Automation.RangeValuePattern]::Pattern }
        'SelectionItem' { [System.Windows.Automation.SelectionItemPattern]::Pattern }
        'ExpandCollapse' { [System.Windows.Automation.ExpandCollapsePattern]::Pattern }
        'Toggle' { [System.Windows.Automation.TogglePattern]::Pattern }
        'ScrollItem' { [System.Windows.Automation.ScrollItemPattern]::Pattern }
      }
      $pattern = $null
      if ($element.TryGetCurrentPattern($patternType, [ref]$pattern)) { $patterns += $patternName }
    }
    $name = ''
    if ($type -in $actionTypes -or $roleHint -eq 'Button') { $name = Protect-ActionName $element.Current.Name }
    $rect = $element.Current.BoundingRectangle
    $controls.Add([PSCustomObject]@{
      index = $i
      control_type = $type
      action_name = $name
      automation_id = Protect-Identifier $element.Current.AutomationId
      class_name = $className
      role_hint = $roleHint
      enabled = [bool]$element.Current.IsEnabled
      offscreen = [bool]$element.Current.IsOffscreen
      bounds = [PSCustomObject]@{
        x = [int][Math]::Round($rect.X); y = [int][Math]::Round($rect.Y)
        width = [int][Math]::Round($rect.Width); height = [int][Math]::Round($rect.Height)
      }
      patterns = $patterns
    })
  } catch {
    # Individual provider failures do not abort bounded read-only discovery.
  }
}

$result = [PSCustomObject]@{
  schema_version = '1.0.0'
  mode = 'desktop_uia_discovery_read_only'
  process_id = $ProcessId
  process_name = $process.ProcessName
  window_title = Protect-ActionName $window.Current.Name
  discovered_at = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
  total_elements_seen = $elements.Count
  controls_returned = $controls.Count
  truncated = ($elements.Count -gt $MaxElements)
  values_read = $false
  actions_executed = $false
  controls = @($controls)
}
$parent = Split-Path -Parent $OutFile
New-Item -ItemType Directory -Path $parent -Force | Out-Null
$result | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath $OutFile -Encoding UTF8
Write-Output ($result | ConvertTo-Json -Depth 3 -Compress)

# EminQA Windows Desktop Good Control App (WinForms, zero external deps)
param([string]$DataFile = (Join-Path $env:TEMP 'eminqa-good-desktop.txt'))
Add-Type -AssemblyName System.Windows.Forms, System.Drawing

$form = New-Object System.Windows.Forms.Form
$form.Text = 'EminQA Good Desktop App'
$form.Size = New-Object System.Drawing.Size(420, 260)
$form.StartPosition = 'CenterScreen'

$lblA = New-Object System.Windows.Forms.Label
$lblA.Text = 'A:'
$lblA.Location = New-Object System.Drawing.Point(20, 20)
$lblA.AutoSize = $true

$txtA = New-Object System.Windows.Forms.TextBox
$txtA.Name = 'InputA'
$txtA.AccessibleName = 'InputA'
$txtA.Text = '2'
$txtA.Location = New-Object System.Drawing.Point(60, 18)
$txtA.Width = 80

$lblB = New-Object System.Windows.Forms.Label
$lblB.Text = 'B:'
$lblB.Location = New-Object System.Drawing.Point(160, 20)
$lblB.AutoSize = $true

$txtB = New-Object System.Windows.Forms.TextBox
$txtB.Name = 'InputB'
$txtB.AccessibleName = 'InputB'
$txtB.Text = '3'
$txtB.Location = New-Object System.Drawing.Point(190, 18)
$txtB.Width = 80

$btnCalc = New-Object System.Windows.Forms.Button
$btnCalc.Name = 'BtnCalc'
$btnCalc.AccessibleName = 'Topla'
$btnCalc.Text = 'Topla'
$btnCalc.Location = New-Object System.Drawing.Point(20, 60)

$lblResult = New-Object System.Windows.Forms.Label
$lblResult.Name = 'ResultLabel'
$lblResult.Text = 'Sonuc: -'
$lblResult.Location = New-Object System.Drawing.Point(120, 65)
$lblResult.AutoSize = $true

$btnSave = New-Object System.Windows.Forms.Button
$btnSave.Name = 'BtnSave'
$btnSave.AccessibleName = 'Kaydet'
$btnSave.Text = 'Kaydet'
$btnSave.Location = New-Object System.Drawing.Point(20, 105)

$lblStatus = New-Object System.Windows.Forms.Label
$lblStatus.Name = 'StatusLabel'
$lblStatus.Text = if (Test-Path $DataFile) { "Kayitli: $(Get-Content $DataFile -Raw)" } else { 'Henuz kayit yok' }
$lblStatus.Location = New-Object System.Drawing.Point(120, 110)
$lblStatus.AutoSize = $true

$btnCalc.Add_Click({
  $a = 0; $b = 0
  if ([int]::TryParse($txtA.Text, [ref]$a) -and [int]::TryParse($txtB.Text, [ref]$b)) {
    $lblResult.Text = "Sonuc: $($a + $b)"
  } else {
    $lblResult.Text = 'Hata: gecersiz sayi'
  }
})

$btnSave.Add_Click({
  Set-Content -Path $DataFile -Value $lblResult.Text -Encoding UTF8 -NoNewline
  $lblStatus.Text = "Kayitli: $($lblResult.Text)"
})

$form.Controls.AddRange(@($lblA, $txtA, $lblB, $txtB, $btnCalc, $lblResult, $btnSave, $lblStatus))
[void]$form.ShowDialog()

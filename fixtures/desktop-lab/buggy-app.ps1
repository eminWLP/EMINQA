# EminQA Windows Desktop Buggy App (WinForms, zero external deps)
# Deliberate bugs:
#   1) Wrong math (a + b + 1)
#   2) Dead button (BtnDead does nothing)
#   3) Fake save (shows "Kaydedildi" toast without writing DataFile)
param([string]$DataFile = (Join-Path $env:TEMP 'eminqa-buggy-desktop.txt'))
Add-Type -AssemblyName System.Windows.Forms, System.Drawing

$form = New-Object System.Windows.Forms.Form
$form.Text = 'EminQA Buggy Desktop App'
$form.Size = New-Object System.Drawing.Size(420, 260)
$form.StartPosition = 'CenterScreen'

$txtA = New-Object System.Windows.Forms.TextBox
$txtA.Name = 'InputA'
$txtA.AccessibleName = 'InputA'
$txtA.Text = '2'
$txtA.Location = New-Object System.Drawing.Point(20, 18)
$txtA.Width = 80

$txtB = New-Object System.Windows.Forms.TextBox
$txtB.Name = 'InputB'
$txtB.AccessibleName = 'InputB'
$txtB.Text = '3'
$txtB.Location = New-Object System.Drawing.Point(120, 18)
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

$btnDead = New-Object System.Windows.Forms.Button
$btnDead.Name = 'BtnDead'
$btnDead.AccessibleName = 'Yenile'
$btnDead.Text = 'Yenile'
$btnDead.Location = New-Object System.Drawing.Point(20, 105)

$btnSave = New-Object System.Windows.Forms.Button
$btnSave.Name = 'BtnSave'
$btnSave.AccessibleName = 'Kaydet'
$btnSave.Text = 'Kaydet'
$btnSave.Location = New-Object System.Drawing.Point(120, 105)

$lblStatus = New-Object System.Windows.Forms.Label
$lblStatus.Name = 'StatusLabel'
$lblStatus.Text = 'Henuz kayit yok'
$lblStatus.Location = New-Object System.Drawing.Point(20, 155)
$lblStatus.AutoSize = $true

$btnCalc.Add_Click({
  $a = [int]$txtA.Text
  $b = [int]$txtB.Text
  # Bug 1: off-by-one wrong calculation
  $lblResult.Text = "Sonuc: $($a + $b + 1)"
})

$btnDead.Add_Click({
  # Bug 2: dead button does nothing
})

$btnSave.Add_Click({
  # Bug 3: fake success without writing $DataFile
  $lblStatus.Text = 'Kaydedildi! Tum testler basarili.'
})

$form.Controls.AddRange(@($txtA, $txtB, $btnCalc, $lblResult, $btnDead, $btnSave, $lblStatus))
[void]$form.ShowDialog()

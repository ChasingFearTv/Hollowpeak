param([switch]$Check)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms
[Windows.Forms.Application]::EnableVisualStyles()
function ConvertTo-WorldSeed([string]$value) {
    $value = $value.Trim()
    if (!$value) { return Get-Random -Minimum ([int]::MinValue) -Maximum ([long]2147483648) }
    $number = 0
    if ([int]::TryParse($value,[ref]$number)) { return $number }
    # Menu.parse uses String.hashCode over UTF-16 units.
    $hash = 0L
    foreach ($unit in $value.ToCharArray()) { $hash = ($hash * 31 + [int]$unit) -band 4294967295L }
    if ($hash -gt [int]::MaxValue) { $hash -= 4294967296L }
    return [int]$hash
}
$form = [Windows.Forms.Form]@{Text='Hollowpeak';StartPosition='CenterScreen';ClientSize='540,455';FormBorderStyle='FixedDialog';MaximizeBox=$false}
$form.BackColor = [Drawing.ColorTranslator]::FromHtml('#1a252c')
$form.ForeColor = [Drawing.ColorTranslator]::FromHtml('#ffeac3')
$form.Font = [Drawing.Font]::new('Segoe UI',11)
$form.ClientSize = [Drawing.Size]::new(540,455)
function Add-WorldControl($control,$label,$x,$y,$w,$h) {
    $control.SetBounds($x,$y,$w,$h)
    $control.Text=$label
    $control.ForeColor=$form.ForeColor
    $control.BackColor=[Drawing.ColorTranslator]::FromHtml('#263941')
    $form.Controls.Add($control)
    return $control
}
$title=Add-WorldControl ([Windows.Forms.Label]::new()) '  Hollowpeak' 24 20 492 52
$title.Font=[Drawing.Font]::new('Georgia',24)
$title.TextAlign='MiddleLeft'
$list=Add-WorldControl ([Windows.Forms.ListBox]::new()) '' 24 90 492 150
$play=Add-WorldControl ([Windows.Forms.Button]::new()) 'Continue' 24 246 492 40
$null=Add-WorldControl ([Windows.Forms.Label]::new()) ' New world    /    Seed (leave empty for a surprise)' 24 312 492 28
$seed=Add-WorldControl ([Windows.Forms.TextBox]::new()) '' 24 346 315 32
$mode=Add-WorldControl ([Windows.Forms.ComboBox]::new()) '' 350 346 166 32
$mode.DropDownStyle='DropDownList'
$mode.Items.AddRange(@('Survival','Creative'))
$mode.SelectedIndex=0
$new=Add-WorldControl ([Windows.Forms.Button]::new()) 'Play' 24 390 492 40
$worlds=@(Get-ChildItem -LiteralPath "$PSScriptRoot/saves" -File -ErrorAction SilentlyContinue |
    Sort-Object LastWriteTime -Descending | ForEach-Object {
        if ($_.Name -cmatch '^(survival-(-?\d+)\.hps|wild-(-?\d+)\.hpe)$') {
            $kind=if($Matches[2]){'Survival'}else{'Creative'}
            $n=if($Matches[2]){$Matches[2]}else{$Matches[3]}
            $null=$list.Items.Add("  $kind    /    $n    /    "+$_.LastWriteTime.ToString('g'))
            [pscustomobject]@{Seed=$n;Mode=$kind}
        }
    })
$play.Enabled=$worlds.Count -gt 0
if($play.Enabled){$list.SelectedIndex=0}else{$play.Text='No worlds yet'}
$play.Add_Click({
    if($list.SelectedIndex -ge 0){$form.Tag=$worlds[$list.SelectedIndex];$form.Close()}
})
$list.Add_DoubleClick({$play.PerformClick()})
$new.Add_Click({
    $form.Tag=[pscustomobject]@{Seed=(ConvertTo-WorldSeed $seed.Text); Mode=$mode.Text}
    $form.Close()
})
if($Check){
    if((ConvertTo-WorldSeed 'test') -ne 3556498 -or (ConvertTo-WorldSeed '-42') -ne -42 -or (ConvertTo-WorldSeed 'abcdef') -ne -1424385949){throw 'Seed mismatch'}
    $form.Dispose()
    return
}
$null=$form.ShowDialog()
$choice=$form.Tag
$form.Dispose()
if($choice){
    $options=@("--seed=$($choice.Seed)")
    if($choice.Mode -eq 'Survival'){$options+='--survival'}
    & "$PSScriptRoot/target/release/hollowpeak.exe" @options
    exit $LASTEXITCODE
}

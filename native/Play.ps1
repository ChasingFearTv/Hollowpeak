param([switch]$Check,[switch]$Profile)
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
$form = [Windows.Forms.Form]@{Text='Hollowpeak';StartPosition='CenterScreen';ClientSize='540,550';FormBorderStyle='FixedDialog';MaximizeBox=$false}
$form.BackColor = [Drawing.ColorTranslator]::FromHtml('#1a252c')
$form.ForeColor = [Drawing.ColorTranslator]::FromHtml('#ffeac3')
$form.Font = [Drawing.Font]::new('Segoe UI',11)
$form.ClientSize = [Drawing.Size]::new(540,550)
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
$null=Add-WorldControl ([Windows.Forms.Label]::new()) ' Terrain geometry' 24 388 315 30
$terrain=Add-WorldControl ([Windows.Forms.ComboBox]::new()) '' 350 388 166 32
$terrain.DropDownStyle='DropDownList'
$terrain.Items.AddRange(@('Cubic','Smooth (test)'))
$terrain.SelectedIndex=0
$null=Add-WorldControl ([Windows.Forms.Label]::new()) ' Frame pacing' 24 432 315 30
$pace=Add-WorldControl ([Windows.Forms.ComboBox]::new()) '' 350 432 166 32
$pace.DropDownStyle='DropDownList'
$pace.Items.AddRange(@('Uncapped','VSync','60','90','120','144','165','240','360'))
$pace.SelectedIndex=0
$new=Add-WorldControl ([Windows.Forms.Button]::new()) 'Play' 24 484 492 40
function Get-WorldInfo([string]$name){
    if($name -cmatch '^(survival|wild)-(smooth-)?(-?\d+)\.(hps|hpe)$'){
        if(($Matches[1] -eq 'survival') -ne ($Matches[4] -eq 'hps')){return}
        [pscustomobject]@{Seed=$Matches[3];Mode=$(if($Matches[1] -eq 'survival'){'Survival'}else{'Creative'});Smooth=[bool]$Matches[2]}
    }
}
$worlds=@(Get-ChildItem -LiteralPath "$PSScriptRoot/saves" -File -ErrorAction SilentlyContinue |
    Sort-Object LastWriteTime -Descending | ForEach-Object {
        $entry=Get-WorldInfo $_.Name
        if($entry){
            $geometry=if($entry.Smooth){'Smooth'}else{'Cubic'}
            $null=$list.Items.Add("  $($entry.Mode) / $geometry / $($entry.Seed) / "+$_.LastWriteTime.ToString('g'))
            $entry
        }
    })
$play.Enabled=$worlds.Count -gt 0
if($play.Enabled){$list.SelectedIndex=0}else{$play.Text='No worlds yet'}
$play.Add_Click({
    if($list.SelectedIndex -ge 0){$form.Tag=$worlds[$list.SelectedIndex];$form.Close()}
})
$list.Add_DoubleClick({$play.PerformClick()})
$new.Add_Click({
    $form.Tag=[pscustomobject]@{Seed=(ConvertTo-WorldSeed $seed.Text); Mode=$mode.Text;Smooth=($terrain.SelectedIndex -eq 1)}
    $form.Close()
})
if($Check){
    if((ConvertTo-WorldSeed 'test') -ne 3556498 -or (ConvertTo-WorldSeed '-42') -ne -42 -or (ConvertTo-WorldSeed 'abcdef') -ne -1424385949){throw 'Seed mismatch'}
    $a=Get-WorldInfo 'survival-smooth--42.hps';$b=Get-WorldInfo 'wild-5.hpe'
    if(!$a.Smooth -or $a.Seed -ne '-42' -or $a.Mode -ne 'Survival' -or $b.Smooth -or $b.Mode -ne 'Creative' -or (Get-WorldInfo 'survival-5.hpe')){throw 'World mode mismatch'}
    $form.Dispose()
    return
}
$null=$form.ShowDialog()
$choice=$form.Tag
$pacing=$pace.Text
$form.Dispose()
if($choice){
    $options=@("--seed=$($choice.Seed)")
    if($choice.Mode -eq 'Survival'){$options+='--survival'}
    if($choice.Smooth){$options+='--smooth'}
    if($pacing -eq 'VSync'){$options+='--vsync'}elseif($pacing -ne 'Uncapped'){$options+="--fps=$pacing"}
    if($Profile){$options+='--profile'}
    & "$PSScriptRoot/target/release/hollowpeak.exe" @options
    exit $LASTEXITCODE
}

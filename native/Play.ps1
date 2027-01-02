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
$form = [Windows.Forms.Form]@{Text='Hollowpeak';StartPosition='CenterScreen';ClientSize='540,898';FormBorderStyle='FixedDialog';MaximizeBox=$false}
$form.BackColor = [Drawing.ColorTranslator]::FromHtml('#1a252c')
$form.ForeColor = [Drawing.ColorTranslator]::FromHtml('#ffeac3')
$form.Font = [Drawing.Font]::new('Segoe UI',11)
$form.AutoScroll=$true
$form.AutoScrollMinSize=[Drawing.Size]::new(520,898)
$available=[Windows.Forms.Screen]::PrimaryScreen.WorkingArea.Height-80
$form.ClientSize = [Drawing.Size]::new(540,[Math]::Min(898,[Math]::Max(400,$available)))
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
function Add-GraphicsChoice($label,$y,$items,$index) {
    $null=Add-WorldControl ([Windows.Forms.Label]::new()) $label 24 $y 315 30
    $c=Add-WorldControl ([Windows.Forms.ComboBox]::new()) '' 350 $y 166 32
    $c.DropDownStyle='DropDownList'
    $c.Items.AddRange([object[]]$items)
    $c.SelectedIndex=$index
    return $c
}
$rd=Add-GraphicsChoice ' Render distance (32-block chunks)' 472 @('2 - Low','3 - Default','4 - Far','5 - Experimental') 1
$fov=Add-GraphicsChoice ' Vertical field of view' 512 @('50','60','68','75','85','95','110') 2
$res=Add-GraphicsChoice ' Window resolution' 552 @('960x540','1280x720','1600x900','1920x1080','2560x1440','3840x2160') 1
$shadow=Add-GraphicsChoice ' Sun shadows' 592 @('Off','1024','2048','4096') 2
$cloud=Add-GraphicsChoice ' Volumetric clouds' 632 @('Off','On') 1
$grass=Add-GraphicsChoice ' Grass distance' 672 @('Off','Low','Normal','High') 2
$tex=Add-GraphicsChoice ' Terrain texture resolution' 712 @('Full','Half','Quarter') 0
$aniso=Add-GraphicsChoice ' Terrain anisotropic filtering' 752 @('1','2','4','8','16') 0
$water=Add-GraphicsChoice ' Water quality' 792 @('Fast','Detailed','Depth-aware (test)') 1
$new=Add-WorldControl ([Windows.Forms.Button]::new()) 'Play' 24 842 492 40
# Store launcher preferences locally, outside the source tree and world saves.
$settingsDir=Join-Path ([Environment]::GetFolderPath('LocalApplicationData')) 'Hollowpeak'
$settingsFile=Join-Path $settingsDir 'native-graphics.json'
$controls=@{radius=$rd;fov=$fov;resolution=$res;shadow=$shadow;cloud=$cloud;grass=$grass;pace=$pace;terrainTextures=$tex;anisotropy=$aniso;waterRefraction=$water}
if(!$Check -and (Test-Path -LiteralPath $settingsFile -PathType Leaf)){
    try{
        if((Get-Item -LiteralPath $settingsFile).Length -gt 16384){throw 'Oversized graphics preferences'}
        $saved=Get-Content -LiteralPath $settingsFile -Raw | ConvertFrom-Json
        foreach($name in $controls.Keys){
            $c=$controls[$name];$index=$c.Items.IndexOf([string]$saved.$name)
            if($index -ge 0){$c.SelectedIndex=$index}
        }
    }catch{Write-Warning "Ignoring invalid graphics preferences: $_"}
}
function Get-GraphicsOptions {
    $argsList=@("--render-distance=$($rd.SelectedIndex+2)","--fov=$($fov.Text)","--resolution=$($res.Text)","--grass=$($grass.Text.ToLowerInvariant())","--terrain-textures=$($tex.Text.ToLowerInvariant())","--anisotropy=$($aniso.Text)")
    if($shadow.SelectedIndex -eq 0){$argsList+='--no-shadows'}else{$argsList+="--shadow-size=$($shadow.Text)"}
    if($cloud.SelectedIndex -eq 0){$argsList+='--no-clouds'}
    if($water.SelectedIndex -eq 0){$argsList+='--simple-water'}elseif($water.SelectedIndex -eq 2){$argsList+='--water-refraction'}
    if($pace.Text -eq 'VSync'){$argsList+='--vsync'}elseif($pace.Text -ne 'Uncapped'){$argsList+="--fps=$($pace.Text)"}
    return $argsList
}
function Get-WorldInfo([string]$name){
    if($name -cmatch '^(survival|wild)-(smooth-)?(-?\d+)\.(hps|hpe)$'){
        if(($Matches[1] -eq 'survival') -ne ($Matches[4] -eq 'hps')){return}
        [pscustomobject]@{Seed=$Matches[3];Mode=$(if($Matches[1] -eq 'survival'){'Survival'}else{'Creative'});Smooth=[bool]$Matches[2]}
    }
}
# Exit codes come from cannot_open in src/main.rs.
function Get-WorldProblem([int]$code){
    if($code -eq 3){return "This world was made with a different version of Hollowpeak and cannot be opened here.`n`nIts file has not been changed. To play this version, start a new world with a different seed."}
    if($code -eq 4){return "This world could not be opened. It may be open in another window, or its file may be damaged.`n`nIts file has not been changed. The console window shows the details."}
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
    if((Get-WorldProblem 0) -or (Get-WorldProblem 1) -or (Get-WorldProblem 3) -notmatch 'new world' -or (Get-WorldProblem 4) -notmatch 'damaged'){throw 'World problem message mismatch'}
    $defaultArgs=@(Get-GraphicsOptions)
    foreach($expected in '--render-distance=3','--fov=68','--resolution=1280x720','--shadow-size=2048','--grass=normal','--terrain-textures=full','--anisotropy=1'){
        if($expected -notin $defaultArgs){throw "Missing default graphics argument: $expected"}
    }
    $rd.SelectedIndex=3;$shadow.SelectedIndex=0;$cloud.SelectedIndex=0;$grass.SelectedIndex=0;$tex.SelectedIndex=2;$aniso.SelectedIndex=4;$water.SelectedIndex=2
    $changedArgs=@(Get-GraphicsOptions)
    foreach($expected in '--render-distance=5','--no-shadows','--no-clouds','--grass=off','--terrain-textures=quarter','--anisotropy=16','--water-refraction'){
        if($expected -notin $changedArgs){throw "Missing changed graphics argument: $expected"}
    }
    $water.SelectedIndex=0
    if('--simple-water' -notin @(Get-GraphicsOptions)){throw 'Missing fast water argument'}
    $form.Dispose()
    return
}
$null=$form.ShowDialog()
$choice=$form.Tag
$graphicsArgs=@(Get-GraphicsOptions)
if($choice){
    try{
        $saved=@{};foreach($name in $controls.Keys){$saved[$name]=$controls[$name].Text}
        New-Item -ItemType Directory -Path $settingsDir -Force | Out-Null
        $temp=$settingsFile+'.tmp'
        $saved | ConvertTo-Json | Set-Content -LiteralPath $temp -Encoding UTF8
        Move-Item -LiteralPath $temp -Destination $settingsFile -Force
    }catch{Write-Warning "Could not save graphics preferences: $_"}
}
$form.Dispose()
if($choice){
    $options=@("--seed=$($choice.Seed)")
    if($choice.Mode -eq 'Survival'){$options+='--survival'}
    if($choice.Smooth){$options+='--smooth'}
    $options+=$graphicsArgs
    if($Profile){$options+='--profile'}
    & "$PSScriptRoot/target/release/hollowpeak.exe" @options
    $code=$LASTEXITCODE
    $problem=Get-WorldProblem $code
    if($problem){
        $null=[Windows.Forms.MessageBox]::Show($problem,'Hollowpeak','OK','Information')
        # Return to the launcher so the player can start another world.
        & $PSCommandPath -Profile:$Profile
        exit $LASTEXITCODE
    }
    exit $code
}

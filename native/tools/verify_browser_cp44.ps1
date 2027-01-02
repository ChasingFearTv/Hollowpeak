# Windows PowerShell 5.1 or PowerShell 7. Run against the full real checkout.
param([switch]$FullPrepare,[switch]$Benchmark)
$ErrorActionPreference='Stop'
$root=(Resolve-Path "$PSScriptRoot/../..").Path
Push-Location $root
$log=$null
$feedback=$null
$failures=New-Object 'System.Collections.Generic.List[string]'
$previousBacktrace=$env:RUST_BACKTRACE
$env:RUST_BACKTRACE="1"
$previousNativeRoot=$env:HOLLOWPEAK_NATIVE_ROOT
$env:HOLLOWPEAK_NATIVE_ROOT=Join-Path $root 'native'
# Start-Process redirects native output directly to files. PowerShell 5.1
# transcription and its native-error stream are not reliable capture mechanisms.
function Invoke-Captured([string]$Name,[string]$Program,[string[]]$Arguments) {
    $out=Join-Path $feedback "$Name.stdout.txt"
    $err=Join-Path $feedback "$Name.stderr.txt"
    $exe=(Get-Command $Program -CommandType Application -ErrorAction Stop | Select-Object -First 1).Source
    $working=(Get-Location).Path
    Write-Host "RUN: $Name $Program $($Arguments -join ' ')"
    # Start-Process flattens ArgumentList under Windows PowerShell. Quote the
    # generated paths if the checkout is in a directory with spaces.
    $quoted=@($Arguments | ForEach-Object { if($_ -match '\s'){'"'+$_+'"'}else{$_} })
    # PowerShell 5.1 Start-Process -Wait can block on the enclosing job even
    # after rustc has exited. Wait on the command itself and drain both pipes.
    $info=New-Object Diagnostics.ProcessStartInfo
    $info.FileName=$exe
    $info.Arguments=$quoted -join ' '
    $info.WorkingDirectory=$working
    $info.UseShellExecute=$false
    $info.CreateNoWindow=$true
    $info.RedirectStandardOutput=$true
    $info.RedirectStandardError=$true
    $proc=[Diagnostics.Process]::Start($info)
    try {
        $stdout=$proc.StandardOutput.ReadToEndAsync()
        $stderr=$proc.StandardError.ReadToEndAsync()
        $proc.WaitForExit()
        [IO.File]::WriteAllText($out,$stdout.GetAwaiter().GetResult())
        [IO.File]::WriteAllText($err,$stderr.GetAwaiter().GetResult())
        $rc=$proc.ExitCode
    } finally { $proc.Dispose() }
    foreach($file in @($out,$err)) {
        Write-Host ("--- "+(Split-Path -Leaf $file)+" ---")
        Get-Content -LiteralPath $file -Tail 100 | ForEach-Object { Write-Host $_ }
    }
    Write-Host "EXIT: $Name $rc"
    return $rc
}
# Collect independent failures in one feedback bundle. Build prerequisites still
# fail immediately, and no failure can produce a successful publish receipt.
function Invoke-CheckGroup([string]$GroupLabel,[scriptblock]$Check) {
    try { & $Check } catch {
        $message="$GroupLabel : $($_.Exception.Message)"
        $failures.Add($message)
        Write-Host ("FAIL: "+$message)
    }
}

try {
    $currentBranch=git branch --show-current
    if($LASTEXITCODE -ne 0 -or !$currentBranch -or $currentBranch -eq 'main'){throw 'Validate on the experimental branch or a native feature branch, not main/detached HEAD'}
    git merge-base --is-ancestor 219d2e1d2a7bc9512d70f994b2205c47c73e3ef5 HEAD
    if($LASTEXITCODE -ne 0){throw 'Branch does not descend from the native CP23 checkpoint'}
    $dir=Join-Path $root 'native/target/browser-cp47'
    New-Item -ItemType Directory -Path $dir -Force | Out-Null
    $feedback=Join-Path $dir ('feedback-'+(Get-Date -Format 'yyyyMMdd-HHmmssfff'))
    New-Item -ItemType Directory -Path $feedback -Force | Out-Null
    $log=Join-Path $feedback 'validation.txt' 
    Start-Transcript -Path $log -Force | Out-Null
    Write-Host "PowerShell: $($PSVersionTable.PSVersion)"
    git status --short --branch
    if($LASTEXITCODE){throw 'Cannot read Git status'}
    foreach($name in 'git','rustc','cargo','java','javac'){
        $tool=Get-Command $name -CommandType Application -ErrorAction Stop | Select-Object -First 1
        Write-Host "$name : $($tool.Source)"
    }
    rustc --version
    if($LASTEXITCODE){throw 'Rust compiler unavailable'}
    cargo --version
    if($LASTEXITCODE){throw 'Cargo unavailable'}
    $jdk=javac -version
    if($LASTEXITCODE){throw 'Java compiler unavailable'}
    Write-Host ($jdk -join "`n")
    if(($jdk -join ' ') -notmatch 'javac 25(?:\.|$)'){throw 'Use JDK 25 on PATH, as required by the original build'}
    java --version
    if($LASTEXITCODE){throw 'Java runtime unavailable'}
    if(!$FullPrepare){
        $required=@('out/hp/Gen.class','out/hp/Mesher.class','out-test','native/target/forest.hp1','native/target/materials.hp3','native/target/icons.hp2','native/target/forms.hp1','native/target/furniture.hp1','native/target/rules.hp1','native/target/animals.hp1','native/target/hero.hp1','native/target/clouds.hp1')
        $missing=@($required | Where-Object { !(Test-Path -LiteralPath (Join-Path $root $_)) })
        if($missing.Count){throw ('Missing prepared files: '+($missing -join ', ')+'; rerun with -FullPrepare')}
    }
    # Preserve prior release artifacts for diagnosis; they are not a complete rollback bundle.
    $backup=Join-Path $dir ('prior-'+(Get-Date -Format 'yyyyMMdd-HHmmssfff'))
    foreach($rel in 'native/target/release/hollowpeak.exe','native/target/bridge/kernels.dll'){
        $old=Join-Path $root $rel
        if(Test-Path -LiteralPath $old -PathType Leaf){
            New-Item -ItemType Directory -Path $backup -Force | Out-Null
            Copy-Item -LiteralPath $old -Destination $backup -Force
        }
    }
    # Fail early on code quality before expensive bridge and live tests.
    Push-Location "$root/native"
    try {
        if((Invoke-Captured 'clippy' 'cargo' @('clippy','--release','--locked','--all-targets','--','-D','warnings')) -ne 0){throw 'Strict Clippy failed'}
        Write-Host 'PASS: strict Clippy'
    } finally { Pop-Location }
    if(!$FullPrepare){
    if((Invoke-Captured 'paint-export-compile' 'javac' @('-encoding','UTF-8','-d','out-test','-cp','out;lib/*','native/WaterPaint.java')) -ne 0){throw 'Paint exporter compilation failed'}
    if((Invoke-Captured 'paint-export' 'java' @('--enable-native-access=ALL-UNNAMED','-cp','out;out-test;lib/*','hp.WaterPaint')) -ne 0){throw 'Original paint export failed'}
    }
    # Capture standalone compiler and test output as well as Cargo output.
    # Do not depend on PowerShell's transcript to capture native stderr.
    $standalone=@(
        @('column','column_prep.rs','CP01 column oracle'),
        @('terrain-finish','terrain_finish.rs','CP02 terrain finish oracle'),
        @('material','material_test.rs','CP03 material oracle'),
        @('base','base_test.rs','CP05 base-land (5120 reference rows)'),
        @('mesh','mesh_test.rs','CP05 mesh-stage (5 fixtures, overflow included)'),
        @('smooth-contact','smooth_contact.rs','CP10 original Mover contact (216 fixtures)'),
        @('timing','timing.rs','CP12 fixed-step clock and frame pacing'),
        @('profile','profile.rs','CP12 bounded CPU instrumentation'),
        @('actor-pack','actor_pack.rs','CP13 actor-pack bounds and instanced palette ranges'),
        @('ui-pack','ui_pack.rs','CP14 UI and material pack bounds'),
        @('capture','capture.rs','CP14 screenshot dimensions and padded row conversion'),
        @('cloud-extent','cloud_extent.rs','CP24 bounded cloud dispatch and odd-edge coverage'),
        @('graphics','graphics.rs','CP25 graphics settings and bounds'),
        @('water-view','water_view.rs','CP44 shared fractional water medium'),
        @('paint-pack','paint_pack.rs','CP44 original paint channel contract'),
        @('draw-order','draw_order.rs','CP26 deterministic terrain draw order'),
        @('home-roles','home.rs','CP27 original Home role mapping'),
        @('box-sweep','box_sweep.rs','CP28 shared axis contact kernel'),
        @('mesh-output','mesh_output.rs','CP29 final mesh output and furniture instances'),
        @('audio-bank','audio_bank.rs','CP31 bounded HPEF parser and truncation checks'),
        @('mesh-detail','mesh_detail.rs','CP32 original grass, leaf order and water metadata'),
        @('texture-plan','texture_plan.rs','CP33 texture mip residency offsets'),
        @('water-surface','water_mesh.rs','CP34 original water surface and fluid mask (32 fixtures)'),
        @('mesh-finish','mesh_finish.rs','CP35 original daylight/deep split and stable compaction (134 cases)'),
        @('water-emit','water_emit.rs','CP36 original water vertex and light emission (12 cases)'),
        @('ground-chunk','ground_chunk_test.rs','CP38 complete terrestrial ground producer (8 original Java chunks)'),
        @('column-grid','column_grid_test.rs','CP39 padded climate and original drainage blocks'),
        @('river-profile','river_profile_test.rs','CP42 original waterfall profile'),
        @('river-segments','river_segments.rs','CP43 original ordered river segments'),
        @('drainage','drainage.rs','CP40 exact original downhill search paths (256 cases)')
    )
    # Compile every independent harness before executing any of them. A single
    # missing import must not hide other compiler failures in a feedback cycle.
    $compileFailures=@()
    foreach($t in $standalone){
        $name=$t[0]; $binary=Join-Path $dir ($name+'-tests.exe')
        if((Invoke-Captured ($name+'-compile') 'rustc' @('--edition','2024','-O','--test',('native/src/'+$t[1]),'-o',$binary)) -ne 0){$compileFailures+=$name}
    }
    if($compileFailures.Count -ne 0){$failures.Add('Standalone compilation failed: '+($compileFailures -join ', '))}
    foreach($t in $standalone){
        $name=$t[0]; $binary=Join-Path $dir ($name+'-tests.exe')
        if($compileFailures -contains $name){Write-Host "SKIP: $name tests (compile failed; never run stale binary)";continue}
        Invoke-CheckGroup ($name+' standalone') {
            if((Invoke-Captured ($name+'-tests') $binary @('--nocapture')) -ne 0){throw "$name oracle regression failed"}
            Write-Host ('PASS: '+$t[2])
        }
    }
    $bridgeScript=if($FullPrepare){Join-Path $root 'native/prepare.ps1'}else{Join-Path $root 'native/bridge.ps1'}
    if((Invoke-Captured 'prepare-bridge' 'powershell.exe' @('-NoProfile','-ExecutionPolicy','Bypass','-File',$bridgeScript)) -ne 0){throw 'Preparation or bridge build failed'}
    Write-Host 'PASS: Rust FFM and Java HPL9 adapter build'
    $cp='native/target/bridge;out;out-test;lib/*'
    Invoke-CheckGroup 'ground batch FFM' {
        if((Invoke-Captured 'ground-batch-java-compile' 'javac' @('-d','native/target/bridge','-cp',$cp,'native/tools/GroundChunkCheck.java')) -ne 0){throw 'Ground batch FFM fixture compilation failed'}
        if((Invoke-Captured 'ground-batch-ffm' 'java' @('--enable-native-access=ALL-UNNAMED','-Dhp.verify=false','-cp',$cp,'hp.GroundChunkCheck')) -ne 0){throw 'Ground batch FFM fixture mismatch'}
        Write-Host 'PASS: CP38 direct production FFM complete terrestrial chunks'
    }
    Invoke-CheckGroup 'column grid FFM' {
        if((Invoke-Captured 'column-grid-java-compile' 'javac' @('-d','native/target/bridge','-cp',$cp,'native/tools/GridRowsCheck.java','native/tools/ColumnGridCheck.java')) -ne 0){throw 'Column grid comparison compilation failed'}
        if((Invoke-Captured 'grid-rows-check' 'java' @('-cp',$cp,'hp.GridRowsCheck')) -ne 0){throw 'Grid scheduling regression'}
        if((Invoke-Captured 'column-grid-ffm' 'java' @('--enable-native-access=ALL-UNNAMED','-Dhp.verify=true','-Dhp.nativeLand=true','-Xmx2g','-cp',$cp,'hp.ColumnGridCheck')) -ne 0){throw 'Column grid FFM parity failed'}
        Write-Host 'PASS: CP39 real climate grid and drainage parity'
    }
    Invoke-CheckGroup 'drainage FFM' {
        if((Invoke-Captured 'drainage-java-compile' 'javac' @('-d','native/target/bridge','-cp',$cp,'native/tools/DrainageCheck.java')) -ne 0){throw 'Drainage integration compilation failed'}
        if((Invoke-Captured 'drainage-check' 'java' @('--enable-native-access=ALL-UNNAMED','-Dhp.verify=true','-Dhp.nativeLand=true','-Xmx2g','-cp',$cp,'hp.DrainageCheck')) -ne 0){throw 'Native drainage search or cache qualification failed'}
        Write-Host 'PASS: CP40 actual native search and bounded cache checks'

    }
    Invoke-CheckGroup 'waterfall profile FFM' {
        if((Invoke-Captured 'river-profile-java-compile' 'javac' @('-d','native/target/bridge','-cp',$cp,'native/tools/RiverProfileCheck.java')) -ne 0){throw 'River profile check compilation failed'}
        if((Invoke-Captured 'river-profile-ffm' 'java' @('--enable-native-access=ALL-UNNAMED','-cp',$cp,'hp.RiverProfileCheck')) -ne 0){throw 'Native waterfall profile mismatch'}
        Write-Host 'PASS: CP42 real FFM waterfall profiles'
    }
    Invoke-CheckGroup 'river segment and index FFM' {
        if((Invoke-Captured 'river-segment-java-compile' 'javac' @('-d','native/target/bridge','-cp',$cp,'native/tools/RiverSegmentCheck.java','native/tools/RiverIndexCheck.java')) -ne 0){throw 'River segment/index compilation failed'}
        if((Invoke-Captured 'river-segment-ffm' 'java' @('--enable-native-access=ALL-UNNAMED','-cp',$cp,'hp.RiverSegmentCheck')) -ne 0){throw 'Native segment parity failed'}
        if((Invoke-Captured 'river-index-check' 'java' @('-cp',$cp,'hp.RiverIndexCheck')) -ne 0){throw 'River index order/coverage failed'}
        Write-Host 'PASS: CP43 real FFM segment output and ordered river index'

    }
    Invoke-CheckGroup 'river tile assembly' {
        if((Invoke-Captured 'river-tile-java-compile' 'javac' @('-d','native/target/bridge','-cp',$cp,'native/tools/RiverTileCheck.java','native/tools/RiverTraceCheck.java')) -ne 0){throw 'River tile test compilation failed'}
        if((Invoke-Captured 'river-tile-check' 'java' @('-cp',$cp,'hp.RiverTileCheck')) -ne 0){throw 'River tile ordering or join parity failed'}
        if((Invoke-Captured 'river-trace-check' 'java' @('-cp',$cp,'hp.RiverTraceCheck')) -ne 0){throw 'River lake or level finalization parity failed'}
        Write-Host 'PASS: CP45 ordered tile and lake finalization checks'

    }
    Invoke-CheckGroup 'river path discovery' {
        if((Invoke-Captured 'river-path-java-compile' 'javac' @('-d','native/target/bridge','-cp',$cp,'native/tools/RiverPathCheck.java')) -ne 0){throw 'River path test compilation failed'}
        if((Invoke-Captured 'river-path-check' 'java' @('-cp',$cp,'hp.RiverPathCheck')) -ne 0){throw 'River path discovery or smoothing parity failed'}
        Write-Host 'PASS: CP46 ordered river path discovery and smoothing'
    }
    if((Invoke-Captured 'river-compile' 'javac' @('-d','native/target/bridge','-cp',$cp,'native/tools/RiverCheck.java','native/tools/TreeCheck.java','native/tools/IslandCheck.java','native/tools/MeshOutputCheck.java')) -ne 0){throw 'River oracle compilation failed'}
    Invoke-CheckGroup 'mesh finalization FFM' {
        if((Invoke-Captured 'mesh-finish-java-compile' 'javac' @('-d','native/target/bridge','-cp',$cp,'native/tools/MeshFinishOracle.java','native/tools/MeshFinishCheck.java')) -ne 0){throw 'Mesh finish oracle compilation failed'}
        if((Invoke-Captured 'mesh-finish-check' 'java' @('--enable-native-access=ALL-UNNAMED','-Xmx2g','-cp',$cp,'hp.MeshFinishCheck')) -ne 0){throw 'Native mesh finalization mismatch'}
        Write-Host 'PASS: CP35 real FFM mesh finalization comparison (arrays, counts, bounds, reuse)'
    }
    Invoke-CheckGroup 'water emission FFM' {
        if((Invoke-Captured 'water-emit-java-compile' 'javac' @('-d','native/target/bridge','-cp',$cp,'native/tools/WaterEmitCheck.java')) -ne 0){throw 'Water emit oracle compilation failed'}
        if((Invoke-Captured 'water-emit-check' 'java' @('--enable-native-access=ALL-UNNAMED','-cp',$cp,'hp.WaterEmitCheck')) -ne 0){throw 'Native water emission mismatch'}
    }
    Invoke-CheckGroup 'mesh output FFM' {
        if((Invoke-Captured 'mesh-output-check' 'java' @('--enable-native-access=ALL-UNNAMED','-Dhp.verify=true','-Xmx2g','-cp',$cp,'hp.MeshOutputCheck')) -ne 0){throw 'Mesh output parity mismatch'}
        Write-Host 'PASS: CP29 original mesh output and dense furniture comparison'
    }
    Invoke-CheckGroup 'island FFM' {
        if((Invoke-Captured 'island-check' 'java' @('--enable-native-access=ALL-UNNAMED','-Dhp.verify=true','-Xmx2g','-cp',$cp,'hp.IslandCheck')) -ne 0){throw 'Island mismatch'}
    }
    Invoke-CheckGroup 'tree FFM' {
        if((Invoke-Captured 'tree-check' 'java' @('--enable-native-access=ALL-UNNAMED','-Dhp.verify=true','-cp',$cp,'hp.TreeCheck')) -ne 0){throw 'Tree generation mismatch'}
    }
    Invoke-CheckGroup 'harvest oracle' {
        if((Invoke-Captured 'harvest-check' 'powershell.exe' @('-NoProfile','-ExecutionPolicy','Bypass','-File',(Join-Path $root 'native/tools/check_felling.ps1'))) -ne 0){throw 'Harvest reference failed'}
    }
    Invoke-CheckGroup 'river shaping FFM' {
        if((Invoke-Captured 'river-check' 'java' @('--enable-native-access=ALL-UNNAMED','-Dhp.verify=true','-Xmx2g','-cp',$cp,'hp.RiverCheck')) -ne 0){throw 'River shaping mismatch'}
    }
    if(!$FullPrepare){
        if((Invoke-Captured 'door-audio-compile' 'javac' @('-encoding','UTF-8','-d','out-test','-cp','out;lib/*','native/Effects.java')) -ne 0){throw 'Audio exporter compilation failed'}
        if((Invoke-Captured 'door-audio-prepare' 'java' @('--enable-native-access=ALL-UNNAMED','-Xmx1g','-cp','out;out-test;lib/*','hp.Effects')) -ne 0){throw 'Original audio bank refresh failed'}
    }
    Write-Host 'PASS: original audio bank refresh'
    Invoke-CheckGroup 'edit overlay' {
        if((Invoke-Captured 'edit-request-compile' 'javac' @('-d','native/target/bridge','-cp',$cp,'native/tools/EditRequestCheck.java')) -ne 0){throw 'Edit request test compilation failed'}
        if((Invoke-Captured 'edit-request-check' 'java' @('-cp',$cp,'hp.EditRequestCheck')) -ne 0){throw 'Edit request reuse regression failed'}
        Write-Host 'PASS: CP30/37 reusable HPL9 request parser and pristine overlay restoration'
    }
    $compare=Join-Path $root 'native/tools/compare_worker.ps1'
    foreach($mode in 'cubic','smooth'){
        $compareArgs=@('-NoProfile','-ExecutionPolicy','Bypass','-File',$compare,'-Seed','5')
        if($mode -eq 'cubic'){$compareArgs+='-Cubic';$compareArgs+='-CheckColumnGround'}
        if($mode -eq 'smooth'){$compareArgs+='-CheckScalarRiverFinish'}
        Invoke-CheckGroup ("complete chunks $mode") {
            if((Invoke-Captured ('complete-chunks-'+$mode) 'powershell.exe' $compareArgs) -ne 0){throw "Complete chunk comparison failed ($mode)"}
            Write-Host "PASS: independent complete chunk comparison ($mode)"
        }
    }
    # The surface, plant and tree kernels serve the older terrain only.
    Invoke-CheckGroup 'complete chunks frontier terrain' {
        if((Invoke-Captured 'complete-chunks-frontier' 'powershell.exe' @('-NoProfile','-ExecutionPolicy','Bypass','-File',$compare,'-Seed','5','-Cubic','-CheckColumnGround','-Generation','FRONTIER')) -ne 0){throw 'Frontier terrain chunk comparison failed'}
        Write-Host 'PASS: independent complete chunk comparison (frontier terrain)'
    }
    Invoke-CheckGroup 'complete chunks native base' {
        if((Invoke-Captured 'complete-chunks-native-base' 'powershell.exe' @('-NoProfile','-ExecutionPolicy','Bypass','-File',$compare,'-Seed','-123','-NativeBase','-CheckScalarColumns','-CheckScalarDrainage','-CheckScalarRiverFinish')) -ne 0){throw 'Experimental native base complete chunk comparison failed'}
        Write-Host 'PASS: independent complete chunk comparison (experimental native base)'
    }
    Push-Location "$root/native"
    try {
        if((Invoke-Captured 'release-build' 'cargo' @('build','--release','--locked')) -ne 0){throw 'Release compilation failed'}
        Write-Host 'PASS: release build'
        # Both groups run even if one fails. Never suppress a failing test.
        Invoke-CheckGroup 'Cargo regression suites' {
            $unit=Invoke-Captured 'unit-tests' 'cargo' @('test','--release','--locked','--','--test-threads=1')
            $live=Invoke-Captured 'live-tests' 'cargo' @('test','--release','--locked','--','--ignored','--test-threads=1')
            if($unit -ne 0 -or $live -ne 0){throw "Regression tests failed (unit=$unit, live=$live). Upload feedback.zip."}
            Write-Host 'PASS: full Cargo unit and live regression suites'
        }
        Write-Host 'WARNING: CP11 atomic batch records in both Creative and Survival (and CP06+ Survival records) must not be opened with older executables.'
        Invoke-CheckGroup 'actor packs' {
            if((Invoke-Captured 'actor-pack-real' './target/release/hollowpeak.exe' @('--check-actor-packs')) -ne 0){throw 'Prepared actor pack validation failed; inspect actor-pack-real stderr'}
            Write-Host 'PASS: real prepared actor packs (device-free)'
        }
        Invoke-CheckGroup 'UI packs' {
            if((Invoke-Captured 'ui-pack-real' './target/release/hollowpeak.exe' @('--check-ui-packs')) -ne 0){throw 'Prepared UI/material pack validation failed; inspect ui-pack-real stderr'}
            Write-Host 'PASS: real prepared UI and material packs (device-free)'
        }
        Invoke-CheckGroup 'default Vulkan smoke' {
            if((Invoke-Captured 'smoke-default' './target/release/hollowpeak.exe' @('--smoke','--survival','--seed=1337','--mute')) -ne 0){throw 'Vulkan survival smoke failed'}
            Write-Host 'PASS: default Vulkan survival smoke'
        }
        Invoke-CheckGroup 'native base Vulkan smoke' {
            if((Invoke-Captured 'smoke-native-base' './target/release/hollowpeak.exe' @('--smoke','--survival','--seed=1337','--mute','--native-base')) -ne 0){throw 'Native base-land Vulkan survival smoke failed'}
            Write-Host 'PASS: candidate base-land Vulkan survival smoke'
        }
        Invoke-CheckGroup 'launcher' {
            if((Invoke-Captured 'launcher-check' 'powershell.exe' @('-NoProfile','-ExecutionPolicy','Bypass','-File',(Join-Path $root 'native/Play.ps1'),'-Check')) -ne 0){throw 'Launcher mode/seed validation failed'}
            Write-Host 'PASS: launcher world mode and seed checks'
        }
        Invoke-CheckGroup 'smooth Vulkan smoke' {
            if((Invoke-Captured 'smoke-smooth' './target/release/hollowpeak.exe' @('--smoke','--survival','--seed=1337','--mute','--smooth')) -ne 0){throw 'Smooth-terrain Vulkan survival smoke failed'}
            Write-Host 'PASS: experimental smooth-terrain Vulkan survival smoke'
        }
        Invoke-CheckGroup 'creature Vulkan smoke' {
            if((Invoke-Captured 'smoke-cast' './target/release/hollowpeak.exe' @('--smoke','--survival','--seed=1337','--mute','--cast')) -ne 0){throw 'Animated creature Vulkan smoke failed'}
            Write-Host 'PASS: animated creature Vulkan smoke (instanced batches)'
        }
        Invoke-CheckGroup 'hero Vulkan smoke' {
            if((Invoke-Captured 'smoke-hero' './target/release/hollowpeak.exe' @('--smoke','--survival','--seed=1337','--mute','--hero')) -ne 0){throw 'Hero preview Vulkan smoke failed'}
            Write-Host 'PASS: hero preview Vulkan smoke'
        }
        Invoke-CheckGroup 'cloud Vulkan smoke' {
            if((Invoke-Captured 'smoke-clouds' './target/release/hollowpeak.exe' @('--smoke','--survival','--seed=1337','--mute','--clouds')) -ne 0){throw 'Temporal cloud Vulkan smoke failed'}
            Write-Host 'PASS: 32-frame temporal cloud Vulkan smoke'
        }
        Invoke-CheckGroup 'graphics CLI' {
            if((Invoke-Captured 'graphics-cli' './target/release/hollowpeak.exe' @('--check-graphics','--render-distance=5','--fov=90','--no-shadows','--no-clouds','--grass=off')) -ne 0){throw 'Graphics CLI failed'}
        }
        Invoke-CheckGroup 'graphics transition smoke' {
            if((Invoke-Captured 'graphics-smoke' './target/release/hollowpeak.exe' @('--smoke','--graphics-smoke','--resolution=1279x719','--render-distance=2','--shadow-size=1024','--survival','--seed=1337','--mute')) -ne 0){throw 'Live graphics transition Vulkan smoke failed'}
        }
        Invoke-CheckGroup 'invalid graphics rejection' {
            if((Invoke-Captured 'graphics-invalid' './target/release/hollowpeak.exe' @('--check-graphics','--render-distance=6')) -ne 2){throw 'Invalid graphics argument was not rejected'}
        }
        Invoke-CheckGroup 'terrain quality smoke' {
            if((Invoke-Captured 'texture-quality-smoke' './target/release/hollowpeak.exe' @('--smoke','--survival','--seed=1337','--mute','--terrain-textures=quarter','--anisotropy=16','--resolution=1279x719')) -ne 0){throw 'Terrain quality Vulkan smoke failed'}
            Write-Host 'PASS: CP33 reduced mip residency and requested anisotropic sampler'
        }
        Invoke-CheckGroup 'fast water smoke' {
            if((Invoke-Captured 'water-basic-smoke' './target/release/hollowpeak.exe' @('--smoke','--water-smoke','--simple-water','--survival','--seed=1337','--mute','--resolution=1279x719')) -ne 0){throw 'Water medium and fallback Vulkan smoke failed'}
        }
        Invoke-CheckGroup 'depth-aware water smoke' {
            if((Invoke-Captured 'water-refraction-smoke' './target/release/hollowpeak.exe' @('--smoke','--water-smoke','--water-refraction','--survival','--seed=1337','--mute','--resolution=1279x719')) -ne 0){throw 'Depth-aware water Vulkan smoke failed'}
            $waterLog=Get-Content -LiteralPath (Join-Path $feedback 'water-refraction-smoke.stdout.txt') -Raw
            if($waterLog -notmatch 'scene snapshot enabled=true'){Write-Warning 'Depth-aware water unsupported on this adapter; fallback smoke passed, enhanced path not qualified.'}
            Write-Host 'PASS: CP44 above/below water smoke (see capability report)'

        }
        Write-Host 'Manual CP25 checks: launcher preferences, F5/F6 radius, F7/F8 shadows/clouds, F9 grass, brackets FOV and F11 fullscreen. Larger radii may increase memory and traversal time.' 
        Write-Host 'Manual CP12 checks still required: interactive frame cap, input/pause/resume, camera/creature interpolation, distant respawn and profiling. Smoke paths do not exercise the interactive timing loop.'
        if($Benchmark){
            if((Invoke-Captured 'bench-default' './target/release/hollowpeak.exe' @('--bench','--traverse','--mute')) -ne 0){throw 'Traversal benchmark failed'}
            Write-Host 'PASS: default traversal benchmark; candidate next'
            if((Invoke-Captured 'bench-native-base' './target/release/hollowpeak.exe' @('--bench','--traverse','--mute','--native-base')) -ne 0){throw 'Candidate traversal benchmark failed'}
            Write-Host 'PASS: candidate traversal benchmark (compare full console output; not a full-game baseline)'
        }
    } finally { Pop-Location }
    if($failures.Count -ne 0){throw ('Independent validation failures: '+($failures -join '; '))}
    Write-Host 'CP47 local validation passed. Manual gameplay and parity still need review.'
} catch {
    foreach($failure in $failures){Write-Host ('RECORDED FAILURE: '+$failure)}
    Write-Host ('VALIDATION FAILED: '+$_.Exception.Message)
    throw
} finally {
    if($log){
        Stop-Transcript | Out-Null
        Copy-Item -LiteralPath $log -Destination (Join-Path $dir 'validation.txt') -Force
        # Include only text logs, not generated assets or compiled binaries.
        try {
            Add-Type -AssemblyName System.IO.Compression.FileSystem
            $zip=Join-Path $dir 'feedback.zip'
            if(Test-Path -LiteralPath $zip){Remove-Item -LiteralPath $zip -Force}
            [IO.Compression.ZipFile]::CreateFromDirectory($feedback,$zip)
            Write-Host "Upload: $zip"
        } catch { Write-Host "Feedback ZIP failed; upload logs from $feedback : $_" }
    }
    $env:RUST_BACKTRACE=$previousBacktrace
    $env:HOLLOWPEAK_NATIVE_ROOT=$previousNativeRoot
    Pop-Location
}

# Windows PowerShell 5.1 or PowerShell 7. Run against the full real checkout.
param([switch]$FullPrepare,[switch]$Benchmark)
$ErrorActionPreference='Stop'
$root=(Resolve-Path "$PSScriptRoot/../..").Path
Push-Location $root
$log=$null
$feedback=$null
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
    $proc=Start-Process -FilePath $exe -ArgumentList $Arguments -WorkingDirectory $working -NoNewWindow -Wait -PassThru -RedirectStandardOutput $out -RedirectStandardError $err
    $rc=$proc.ExitCode
    foreach($file in @($out,$err)) {
        Write-Host ("--- "+(Split-Path -Leaf $file)+" ---")
        Get-Content -LiteralPath $file -Tail 100 | ForEach-Object { Write-Host $_ }
    }
    Write-Host "EXIT: $Name $rc"
    return $rc
}
try {
    if ((git branch --show-current) -ne 'experimental/renderer-optimization') { throw 'Unexpected branch' }
    $dir=Join-Path $root 'native/target/browser-cp08'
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
    rustc --edition 2024 -O --test native/src/column_prep.rs -o "$dir/column_tests.exe"
    if($LASTEXITCODE){throw 'Column test compilation failed'}
    & "$dir/column_tests.exe"
    if($LASTEXITCODE){throw 'Column oracle regression failed'}
    Write-Host 'PASS: CP01 column oracle'
    rustc --edition 2024 -O --test native/src/terrain_finish.rs -o "$dir/terrain_finish_tests.exe"
    if($LASTEXITCODE){throw 'Terrain finish test compilation failed'}
    & "$dir/terrain_finish_tests.exe"
    if($LASTEXITCODE){throw 'Terrain finish oracle regression failed'}
    Write-Host 'PASS: CP02 terrain finish oracle'
    rustc --edition 2024 -O --test native/src/material_test.rs -o "$dir/material_tests.exe"
    if($LASTEXITCODE){throw 'Material test compilation failed'}
    & "$dir/material_tests.exe"
    if($LASTEXITCODE){throw 'Material oracle regression failed'}
    Write-Host 'PASS: CP03 material oracle'
    rustc --edition 2024 -O --test native/src/base_test.rs -o "$dir/base_tests.exe"
    if($LASTEXITCODE){throw 'Base-land test compilation failed'}
    & "$dir/base_tests.exe"
    if($LASTEXITCODE){throw 'Base-land oracle regression failed'}
    Write-Host 'PASS: CP05 base-land (5120 reference rows)'
    rustc --edition 2024 -O --test native/src/mesh_test.rs -o "$dir/mesh_tests.exe"
    if($LASTEXITCODE){throw 'Mesh-stage test compilation failed'}
    & "$dir/mesh_tests.exe"
    if($LASTEXITCODE){throw 'Mesh-stage oracle regression failed'}
    Write-Host 'PASS: CP05 mesh-stage (5 fixtures, overflow included)'
    if($FullPrepare){ & "$root/native/prepare.ps1" } else { & "$root/native/bridge.ps1" }
    Write-Host 'PASS: Rust FFM and Java HPL7 adapter build'
    Push-Location "$root/native"
    try {
        if((Invoke-Captured 'release-build' 'cargo' @('build','--release','--locked')) -ne 0){throw 'Release compilation failed'}
        Write-Host 'PASS: release build'
        # Both groups run even if one fails. Never suppress a failing test.
        $unit=Invoke-Captured 'unit-tests' 'cargo' @('test','--release','--locked','--','--test-threads=1')
        $live=Invoke-Captured 'live-tests' 'cargo' @('test','--release','--locked','--','--ignored','--test-threads=1')
        if($unit -ne 0 -or $live -ne 0){throw "Regression tests failed (unit=$unit, live=$live). Upload feedback.zip."}
        Write-Host 'PASS: full Cargo unit and live regression suites'
        Write-Host 'WARNING: New CP06 native survival records are not downgrade-compatible. Do not open them with older executables.'
        if((Invoke-Captured 'clippy' 'cargo' @('clippy','--release','--locked','--all-targets','--','-D','warnings')) -ne 0){throw 'Strict Clippy failed'}
        Write-Host 'PASS: strict Clippy'
        if((Invoke-Captured 'smoke-default' './target/release/hollowpeak.exe' @('--smoke','--survival','--seed=1337','--mute')) -ne 0){throw 'Vulkan survival smoke failed'}
        Write-Host 'PASS: default Vulkan survival smoke'
        if((Invoke-Captured 'smoke-native-base' './target/release/hollowpeak.exe' @('--smoke','--survival','--seed=1337','--mute','--native-base')) -ne 0){throw 'Native base-land Vulkan survival smoke failed'}
        Write-Host 'PASS: candidate base-land Vulkan survival smoke'
        if($Benchmark){
            if((Invoke-Captured 'bench-default' './target/release/hollowpeak.exe' @('--bench','--traverse','--mute')) -ne 0){throw 'Traversal benchmark failed'}
            Write-Host 'PASS: default traversal benchmark; candidate next'
            if((Invoke-Captured 'bench-native-base' './target/release/hollowpeak.exe' @('--bench','--traverse','--mute','--native-base')) -ne 0){throw 'Candidate traversal benchmark failed'}
            Write-Host 'PASS: candidate traversal benchmark (compare full console output; not a full-game baseline)'
        }
    } finally { Pop-Location }
    Write-Host 'CP08 local validation passed. Manual gameplay and parity still need review.'
} catch {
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

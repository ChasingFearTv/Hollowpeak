# Windows PowerShell 5.1 or PowerShell 7. Run against the full real checkout.
param([switch]$FullPrepare,[switch]$Benchmark)
$ErrorActionPreference='Stop'
$root=(Resolve-Path "$PSScriptRoot/../..").Path
Push-Location $root
$log=$null
try {
    if ((git branch --show-current) -ne 'experimental/renderer-optimization') { throw 'Unexpected branch' }
    $dir=Join-Path $root 'native/target/browser-cp03'
    New-Item -ItemType Directory -Path $dir -Force | Out-Null
    $log=Join-Path $dir 'validation.txt'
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
    rustc --edition 2024 -O --test native/src/terrain_finish.rs -o "$dir/terrain_finish_tests.exe"
    if($LASTEXITCODE){throw 'Terrain finish test compilation failed'}
    & "$dir/terrain_finish_tests.exe"
    if($LASTEXITCODE){throw 'Terrain finish oracle regression failed'}
    rustc --edition 2024 -O --test native/src/material_test.rs -o "$dir/material_tests.exe"
    if($LASTEXITCODE){throw 'Material test compilation failed'}
    & "$dir/material_tests.exe"
    if($LASTEXITCODE){throw 'Material oracle regression failed'}
    if($FullPrepare){ & "$root/native/prepare.ps1" } else { & "$root/native/bridge.ps1" }
    Push-Location "$root/native"
    try {
        cargo build --release --locked
        if($LASTEXITCODE){throw 'Release compilation failed'}
        cargo test --release --locked -- --include-ignored --test-threads=1
        if($LASTEXITCODE){throw 'Regression tests failed'}
        cargo clippy --release --locked --all-targets -- -D warnings
        if($LASTEXITCODE){throw 'Strict Clippy failed'}
        & ./target/release/hollowpeak.exe --smoke --survival --seed=1337 --mute
        if($LASTEXITCODE){throw 'Vulkan survival smoke failed'}
        if($Benchmark){
            & ./target/release/hollowpeak.exe --bench --traverse --mute
            if($LASTEXITCODE){throw 'Traversal benchmark failed'}
        }
    } finally { Pop-Location }
    Write-Host 'CP03 local validation passed. Manual gameplay and parity still need review.'
} catch {
    Write-Host ('VALIDATION FAILED: '+$_.Exception.Message)
    throw
} finally {
    if($log){ Stop-Transcript | Out-Null; Write-Host "Upload validation log: $log" }
    Pop-Location
}

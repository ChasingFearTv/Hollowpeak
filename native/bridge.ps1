# Compile an isolated adapter. The unmodified class in out/ remains the oracle.
$ErrorActionPreference='Stop'
$source=Get-Content src/hp/Gen.java
$lattice=@($source | Where-Object { $_.Contains('lat[0][b + k] = y > SEA - 24') })
if ($lattice.Count -ne 1) { throw 'Review the Gen.generate lattice adapter' }
New-Item -ItemType Directory -Force native/target/bridge | Out-Null
$dir='native/target/bridge'
rustc --edition 2024 -O --crate-type cdylib native/src/kernels.rs -o "$dir/kernels.dll"
if ($LASTEXITCODE) { throw 'Rust kernel compilation failed' }
$interp=@($source | Where-Object { $_.Contains('double[] A = lat[q], f = F[q]') })
if ($interp.Count -ne 1) { throw 'Review interpolation adapter' }
$hook='if (Live.VERIFY) { ' + $lattice[0] + ' } kernels.generate(S.seed,X0,Z0,ny);'
$copy='if (Live.VERIFY) { ' + $interp[0] + ' } kernels.copy(ci,ny,F);'
$gen=($source -join "`n").Replace($lattice[0],$hook).Replace($interp[0],$copy)
$gen.Replace('public void generate(Chunk ck)', 'private final Kernels kernels=new Kernels(); public void generate(Chunk ck)') | Set-Content -Encoding utf8NoBOM "$dir/Gen.java"
$mesh=Get-Content -Raw src/hp/Mesher.java
$signature='private void spread(byte[] A, int qt) {'
if(!$mesh.Contains($signature)){throw 'Review mesher adapter'}
$mesh.Replace($signature,$signature+'
    byte[] expected=Live.VERIFY?A.clone():null;
    Kernels.flood(R,A,Q,qt);
    if(Live.VERIFY){
        originalSpread(expected,qt);
        if(!Arrays.equals(expected,A))throw new AssertionError("Light propagation mismatch");
    }
}
private void originalSpread(byte[] A,int qt){') | Set-Content -Encoding utf8NoBOM "$dir/Mesher.java"
javac -d $dir -cp 'out;out-test;lib/*' native/Live.java native/Kernels.java "$dir/Gen.java" "$dir/Mesher.java"
if ($LASTEXITCODE) { throw 'Generator bridge compilation failed' }

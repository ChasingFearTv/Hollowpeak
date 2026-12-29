# Compile an isolated adapter. The unmodified class in out/ remains the oracle.
$ErrorActionPreference='Stop'
$source=Get-Content src/hp/Gen.java
$lattice=@($source | Where-Object { $_.Contains('lat[0][b + k] = y > SEA - 24') })
if ($lattice.Count -ne 1) { throw 'Review the Gen.generate lattice adapter' }
New-Item -ItemType Directory -Force native/target/bridge | Out-Null
$hook='if (Live.VERIFY) { ' + $lattice[0] + ' } Live.lattice(X0,Z0,ny,lat);'
($source -join "`n").Replace($lattice[0],$hook) | Set-Content -Encoding utf8NoBOM native/target/bridge/Gen.java
javac -d native/target/bridge -cp 'out;out-test;lib/*' native/Live.java native/target/bridge/Gen.java
if ($LASTEXITCODE) { throw 'Generator bridge compilation failed' }

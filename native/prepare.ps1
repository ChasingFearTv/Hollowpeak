# PowerShell 7, JDK 25. Run from any directory.
$ErrorActionPreference='Stop'
Push-Location "$PSScriptRoot/.."
try {
    New-Item -ItemType Directory -Force out,out-test,native/target | Out-Null
    Get-ChildItem src -Recurse -Filter '*.java' | ForEach-Object { '"' + $_.FullName.Replace('\','/') + '"' } | Set-Content -Encoding utf8NoBOM native/target/sources.txt
    javac -d out -cp 'lib/*' '@native/target/sources.txt'
    if ($LASTEXITCODE) { throw 'Game compilation failed' }
    javac -d out-test -cp 'out;lib/*' native/Export.java native/Bake.java native/Icons.java native/Furnish.java native/Forms.java native/Rules.java native/Animals.java native/Effects.java native/Heroes.java native/WeatherMaps.java test/View.java
    if ($LASTEXITCODE) { throw 'Tools compilation failed' }
    & "$PSScriptRoot/bridge.ps1"
    foreach ($tool in 'hp.Export','hp.Bake','hp.Icons','hp.Furnish','hp.Forms','hp.Rules','hp.Animals','hp.Effects','hp.Heroes','hp.WeatherMaps') {
        java --enable-native-access=ALL-UNNAMED -Xmx4g '-Dhp.made=test-home/made' -cp 'out;out-test;lib/*' $tool
        if ($LASTEXITCODE) { throw "$tool failed" }
    }
} finally { Pop-Location }


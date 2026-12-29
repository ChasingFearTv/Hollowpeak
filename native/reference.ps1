# Instrument a disposable copy after build.sh.
$ErrorActionPreference='Stop'
New-Item -ItemType Directory -Force out-test/reference | Out-Null
$view=Get-Content -Raw -Encoding UTF8 test/View.java
$loop='int n = 60; for (int i = 0; i < n; i++) step(R, w); glFinish();'
if (!$view.Contains($loop)) { throw 'Review timing loop in test/View.java' }
$sample='int n=1200; long[] samples=new long[n]; long last=t; for(int i=0;i<n;i++){ step(R,w); if(i==n-1) glFinish(); long now=System.nanoTime(); samples[i]=now-last; last=now; }'
$stats='Arrays.sort(samples); System.out.printf("frame ms p50 %.3f p95 %.3f p99 %.3f p99.9 %.3f%n",samples[599]/1e6,samples[1139]/1e6,samples[1187]/1e6,samples[1198]/1e6); int pq ='
$adapted=$view.Replace($loop,$sample).Replace('int pq =',$stats).Replace('Path.of("shots",','Path.of("out-test/reference",')
$utf8=New-Object System.Text.UTF8Encoding($false)
[IO.File]::WriteAllText((Join-Path (Get-Location).Path 'out-test/reference/View.java'), $adapted, $utf8)
javac -encoding UTF-8 -cp 'out;out-test;lib/*' -d out-test/reference out-test/reference/View.java
if ($LASTEXITCODE) { throw 'Compilation failed' }
java '-Dhp.made=test-home/made' '-Dhp.threads=10' '-Dw=2560' '-Dh=1440' '-Dseed=5' '-Dcover=.45' '-Dcirrus=.2' '-Dpreset=2' '-Drt=0' --enable-native-access=ALL-UNNAMED -Xmx6g -XX:+UseZGC -cp 'out-test/reference;out;out-test;lib/*' View 'forest:B1,g+1.7,0,40,-8,.42'
exit $LASTEXITCODE

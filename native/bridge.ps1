# Compile an isolated adapter. The unmodified class in out/ remains the oracle.
$ErrorActionPreference='Stop'
$source=Get-Content -Encoding UTF8 src/hp/Gen.java
$utf8=New-Object System.Text.UTF8Encoding($false)
$lattice=@($source | Where-Object { $_.Contains('lat[0][b + k] = y > SEA - 24') })
if ($lattice.Count -ne 1) { throw 'Review the Gen.generate lattice adapter' }
New-Item -ItemType Directory -Force native/target/bridge | Out-Null
$dir='native/target/bridge'
rustc --edition 2024 -O --crate-type cdylib native/src/kernels.rs -o "$dir/kernels.dll"
if ($LASTEXITCODE) { throw 'Rust kernel compilation failed' }
$interp=@($source | Where-Object { $_.Contains('double[] A = lat[q], f = F[q]') })
if ($interp.Count -ne 1) { throw 'Review interpolation adapter' }
$hook='if (Live.VERIFY) { ' + $lattice[0] + ' } kernels.generate(S.seed,X0,Z0,ny);'
$copy='if (Live.VERIFY) { ' + $interp[0] + ' kernels.copy(ci,ny,F); }'
$gen=($source -join "`n").Replace($lattice[0],$hook).Replace($interp[0],$copy)
$start=[array]::FindIndex([string[]]$source,[Predicate[string]]{param($line) $line.Trim() -eq 'for (int y = 0; y <= yG; y++) {'})
if($start -lt 0 -or !$source[$start+4].Contains('raw[y] = d;') -or $source[$start+5].Trim() -ne '}'){throw 'Review Gen.generate density adapter'}
$loop=$source[$start..($start+5)] -join "`n"
$gen=$gen.Replace($loop,'if(Live.VERIFY){'+$loop+'}
 kernels.density(S.seed,wx,wz,ci,ny,yG,o.h,o.A,inv,rough,open,tight,heart,halls,hold==null?0:hold[ci],chs,raw,ext);')
# Port bank marking, shore containment and slope preparation as one ordered stage.
$bankStart=@($source | Where-Object { $_.TrimStart().StartsWith('boolean[] bank = null;') })
$bankEnd=@($source | Where-Object { $_.Contains('mh = Math.max(Math.max(mh, o.h + o.A)') })
if($bankStart.Count -ne 1 -or $bankEnd.Count -ne 1){throw 'Review Gen.generate column preparation adapter'}
$first=[array]::IndexOf($source,$bankStart[0]); $last=[array]::IndexOf($source,$bankEnd[0])
if($last - $first -ne 7){throw 'Review column preparation stage extent'}
$stage=$source[$first..$last] -join "`n"
if(!$gen.Contains($stage) -or !$stage.Contains('int[] hold = CUBIC')){throw 'Column preparation stage not found'}
$oracle=$stage.Replace('int[] hold = CUBIC','hold = CUBIC')
$replacement='kernels.prepareColumns(cols,CUBIC); int[] hold;
if(Live.VERIFY){'+$oracle+'
 kernels.verifyColumns(cols,hold,mh);
}else{hold=kernels.applyColumns(cols,CUBIC); mh=kernels.maxHeight();}'
$gen=$gen.Replace($stage,$replacement)
# Ore stage: verification runs the exact original code independently on T.
$oreFirst=[array]::FindIndex([string[]]$source,[Predicate[string]]{param($line) $line.Contains('Rng R = new Rng((int) (N.hash(ck.cx, ck.cz, 5)')})
$oreLast=[array]::FindIndex([string[]]$source,[Predicate[string]]{param($line) $line.Contains('if(S.frontier) Frontier.dress')})-1
if($oreFirst -lt 0 -or $oreLast-$oreFirst -ne 6){throw 'Review ore stage extent'}
$oreOriginal=$source[$oreFirst..$oreLast] -join "`n"
if(!$gen.Contains($oreOriginal)){throw 'Original ore stage not found'}
$oreReplacement='{
 Col oreMid=cols[17+17*W];
 int oreFlags=(oreMid.wd>.3?1:0)|(oreMid.T<-.34?2:0)|((oreMid.bio==GLADE||!chs.isEmpty())?4:0)|(mh>330?8:0);
 short[] oreOutput=Live.VERIFY?T.clone():T;
 Kernels.ores(oreOutput,walls,wn,(int)(N.hash(ck.cx,ck.cz,5)*4294967296.0),oreFlags);
 if(Live.VERIFY){'+$oreOriginal+'
 if(!Arrays.equals(T,oreOutput))throw new AssertionError("ore stage mismatch");}
}'
$gen=$gen.Replace($oreOriginal,$oreReplacement)
# Final cubic bank repair occurs after structures and trees; retain that order.
$sealFirst=[array]::FindIndex([string[]]$source,[Predicate[string]]{param($line) $line.Contains('if (hold != null) for (int z = 0;')})
$sealLast=[array]::FindIndex([string[]]$source,[Predicate[string]]{param($line) $line.Contains('ck.falls = Isles.falls')})-1
if($sealFirst -lt 0 -or $sealLast-$sealFirst -ne 1){throw 'Review final bank stage extent'}
$sealOriginal=$source[$sealFirst..$sealLast] -join "`n"
if(!$gen.Contains($sealOriginal)){throw 'Original bank stage not found'}
$sealReplacement='if(hold!=null){
 short[] bankT=Live.VERIFY?T.clone():T; byte[] bankD=Live.VERIFY?D.clone():D;
 boolean sealed=kernels.sealBanks(bankT,bankD,ck.level,cols);
 if(Live.VERIFY||!sealed){'+$sealOriginal+'
 if(Live.VERIFY&&sealed&&(!Arrays.equals(bankT,T)||!Arrays.equals(bankD,D)))throw new AssertionError("final bank mismatch");}
}'
$gen=$gen.Replace($sealOriginal,$sealReplacement)
# Ground material classification; original island columns are deliberately retained.
$matFirst=[array]::FindIndex([string[]]$source,[Predicate[string]]{param($line) $line.Contains('int depth = 99, cv = STONE;')})
$matLast=[array]::FindIndex([string[]]$source,[Predicate[string]]{param($line) $line.Contains('Rng R = new Rng((int) (N.hash(ck.cx, ck.cz, 5)')})-2
if($matFirst -lt 0 -or $matLast-$matFirst -ne 19 -or $source[$matLast].Trim() -ne '}'){throw 'Review material stage extent'}
$matOriginal=$source[$matFirst..$matLast] -join "`n"
if(!$gen.Contains($matOriginal)){throw 'Original material stage not found'}
$matReplacement='int firstWall=wn; boolean classified=kernels.classify(S.seed,wx,wz,ci,yG,yTop,o,inH,raw,ext,sky,ck);
if(Live.VERIFY||!classified){'+$matOriginal+'}
if(classified)wn=kernels.applyMaterial(ck,ci,walls,firstWall,Live.VERIFY,wn);'
$gen=$gen.Replace($matOriginal,$matReplacement)
# Base climate and coast: retain original output in verification mode, and keep
# the production backend opt-in until seed compatibility is qualified.
$landSignature='Col land(double x, double z, Col o) {'
if(!$gen.Contains($landSignature)){throw 'Review base land adapter'}
$landAdapter='Col land(double x,double z,Col o){
    if(Live.VERIFY){Col result=originalLand(x,z,o); Kernels.land(S.seed,x,z,S.style.ordinal(),S.frontier,result,true); return result;}
    if(Live.NATIVE_LAND){Kernels.land(S.seed,x,z,S.style.ordinal(),S.frontier,o,false); return o;}
    return originalLand(x,z,o);
}
private Col originalLand(double x, double z, Col o) {'
$gen=$gen.Replace($landSignature,$landAdapter)
[IO.File]::WriteAllText((Join-Path (Get-Location).Path "$dir/Gen.java"), $gen.Replace('public void generate(Chunk ck) {', 'private Kernels nativeScratch; public void generate(Chunk ck) { if(nativeScratch==null)nativeScratch=new Kernels(); Kernels kernels=nativeScratch;'), $utf8)
$mesh=Get-Content -Raw -Encoding UTF8 src/hp/Mesher.java
$signature='private void light() {'
if(!$mesh.Contains($signature)){throw 'Review mesher adapter'}
$adaptedMesh=$mesh.Replace($signature,$signature+'
    Kernels.light(R,sky,warm,cool,top,low);
    if(Live.VERIFY){
        byte[] s=sky.clone(),w=warm.clone(),c=cool.clone();
        int[] t=top.clone(),l=low.clone();
        originalLight();
        if(!Arrays.equals(s,sky)||!Arrays.equals(w,warm)||!Arrays.equals(c,cool)||
           !Arrays.equals(t,top)||!Arrays.equals(l,low))throw new AssertionError("Mesher.light mismatch");
    }
}
private void originalLight(){')
# CP05 moves ordered surface-net position/normal generation and two full
# preparation loops to Rust. Retain the exact original shading and face emission.
$meshLines=Get-Content -Encoding UTF8 src/hp/Mesher.java
$lightLines=@($meshLines | Where-Object { $_.Contains('short[] lt = new short[VOX];') })
$edLines=@($meshLines | Where-Object { $_.Contains('ED[d + y] = KV[t]') })
if($lightLines.Count -ne 1 -or $edLines.Count -ne 1){throw 'Review mesh preparation adapters'}
$lightOriginal=$lightLines[0].Trim()
$lightReplacement='short[] lt = new short[VOX];
if(Live.VERIFY){'+$lightOriginal.Replace('short[] lt = new short[VOX];','')+'
    short[] checked=new short[VOX]; Kernels.packedLight(R,sky,warm,cool,top,checked);
    if(!Arrays.equals(lt,checked))throw new AssertionError("packed light mismatch");
}else{Kernels.packedLight(R,sky,warm,cool,top,lt);}'
$adaptedMesh=$adaptedMesh.Replace($lightOriginal,$lightReplacement)
$edOriginal=$edLines[0].Trim()
$edReplacement='if(Live.VERIFY){'+$edOriginal+'
    float[] checked=ED.clone(); Kernels.densityWindow(R,RD,yMax,checked);
    if(!Arrays.equals(ED,checked))throw new AssertionError("density window mismatch");
}else{Kernels.densityWindow(R,RD,yMax,ED);}'
$adaptedMesh=$adaptedMesh.Replace($edOriginal,$edReplacement)
# Extract the canonical vertex shading body for both original and native loops.
$shadeStart=[array]::FindIndex([string[]]$meshLines,[Predicate[string]]{param($line) $line.Contains('double r = 0, gg = 0, b = 0, w0 = 0')})
$shadeEnd=[array]::FindIndex([string[]]$meshLines,[Predicate[string]]{param($line) $line.Contains('VI[y + H * (cx + C * cz)] = V(')})
if($shadeStart -lt 0 -or $shadeEnd-$shadeStart -ne 8){throw 'Review surface vertex shading extent'}
$shade=$meshLines[$shadeStart..$shadeEnd] -join "`n"
# Read -Raw may retain CRLF. Normalize before multiline replacements.
$adaptedMesh=$adaptedMesh.Replace("`r`n","`n")
if(!$adaptedMesh.Contains($shade)){throw 'Original surface shading not found'}
$shadeCall='shadeGround(cx,cz,y,rb,ro,px,py,pz,nx,ny,nz);'
$adaptedMesh=$adaptedMesh.Replace($shade,$shadeCall)
$groundStart='private void ground(int yMax) {'
if(!$adaptedMesh.Contains($groundStart)){throw 'Review surface vertex adapter'}
$helper='private Kernels.GroundScratch groundScratch;
private void shadeGround(int cx,int cz,int y,int rb,int[] ro,double px,double py,double pz,double nx,double ny,double nz){
    double gx=P-1+cx+px, gy=y+py, gz=P-1+cz+pz;
'+$shade+'
}
private void ground(int yMax) {'
$adaptedMesh=$adaptedMesh.Replace($groundStart,$helper)
$vertexStart='for (int cz = 0; cz < C; cz++) for (int cx = 0; cx < C; cx++) {'
$vertexEnd='gq.n = 0;'+"`n"+'        for (int z = 0; z < CS; z++)'
if(!$adaptedMesh.Contains($vertexStart) -or !$adaptedMesh.Contains($vertexEnd)){throw 'Review surface vertex loop anchors'}
$nativeStart='if(groundScratch==null)groundScratch=new Kernels.GroundScratch();
int vertexCount=groundScratch.prepare(R,RD,ED,yMax);
if(!Live.VERIFY&&vertexCount>=0){
    for(int n=0;n<vertexCount;n++){
        int cell=groundScratch.ids[n], y=cell%H, cx=cell/H%C, cz=cell/H/C;
        int rb=H*(P-1+cx+RS*(P-1+cz)), q=n*6; double[] v=groundScratch.vertices;
        shadeGround(cx,cz,y,rb,ro,v[q],v[q+1],v[q+2],v[q+3],v[q+4],v[q+5]);
    }
}else{
'+$vertexStart
$adaptedMesh=$adaptedMesh.Replace($vertexStart,$nativeStart)
# Only the original loop has the exact standalone shade call.
$adaptedMesh=$adaptedMesh.Replace($shadeCall,'if(Live.VERIFY)groundScratch.verify(y+H*(cx+C*cz),px,py,pz,nx,ny,nz); '+$shadeCall)
$adaptedMesh=$adaptedMesh.Replace($vertexEnd,'if(Live.VERIFY)groundScratch.finishVerify();
}'+"`n"+$vertexEnd)
[IO.File]::WriteAllText((Join-Path (Get-Location).Path "$dir/Mesher.java"), $adaptedMesh, $utf8)
javac -encoding UTF-8 -d $dir -cp 'out;out-test;lib/*' native/Live.java native/Kernels.java native/CollisionTables.java "$dir/Gen.java" "$dir/Mesher.java"
if ($LASTEXITCODE) { throw 'Generator bridge compilation failed' }


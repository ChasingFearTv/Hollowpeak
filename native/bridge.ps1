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
$hook='boolean groundBatch=Live.GROUND_BATCH&&!S.ecology&&isl.isEmpty(); if (Live.VERIFY) { ' + $lattice[0] + ' } if(Live.VERIFY||!groundBatch) kernels.generate(S.seed,X0,Z0,ny);'
$copy='if (Live.VERIFY) { ' + $interp[0] + ' kernels.copy(ci,ny,F); }'
$gen=($source -join "`n").Replace($lattice[0],$hook).Replace($interp[0],$copy).Replace('if (lat[0] == null)', 'if (Live.VERIFY && lat[0] == null)')
$start=[array]::FindIndex([string[]]$source,[Predicate[string]]{param($line) $line.Trim() -eq 'for (int y = 0; y <= yG; y++) {'})
if($start -lt 0 -or !$source[$start+4].Contains('raw[y] = d;') -or $source[$start+5].Trim() -ne '}'){throw 'Review Gen.generate density adapter'}
$loop=$source[$start..($start+5)] -join "`n"
$gen=$gen.Replace($loop,'if(Live.VERIFY){'+$loop+'}
 kernels.density(S.seed,wx,wz,ci,ny,yG,o.h,o.A,inv,rough,open,tight,heart,halls,hold==null?0:hold[ci],chs,raw,ext);')
# CP39: a complete padded climate grid and tile-aligned river row segments.
# Default production stays on original scalar land/river; verification compares
# the candidate but retains the original column state for subsequent stages.
$sample=@($source | Where-Object { $_.Contains('column(X0 + i - 1 + .5, Z0 + j - 1 + .5, cols[i + j * W]);') })
if($sample.Count -ne 1 -or !$gen.Contains($sample[0])){throw 'Review terrain window sampling anchor'}
$gen=$gen.Replace($sample[0],'if(Live.NATIVE_LAND&&Live.COLUMN_BATCH&&!Live.VERIFY){kernels.columnGrid(this,X0,Z0,cols);}else{
'+$sample[0]+'
if(Live.VERIFY&&Live.NATIVE_LAND&&Live.COLUMN_BATCH)kernels.verifyColumnGrid(this,X0,Z0,cols);
}')
# Ecology rewrote surface materials, soil layers, plants and tree shapes. Their
# kernels implement Classic and Frontier only, so Ecology runs the original Java.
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
# Wrap the complete terrestrial loop after selecting the native candidate.
# Verification executes the original path and compares full arrays before ores.
$groundStart=@($source | Where-Object { $_.Contains('double[] raw = new double[H + 2]') })
if($groundStart.Count -ne 1 -or !$gen.Contains($groundStart[0])){throw 'Review ground batch start'}
$gen=$gen.Replace($groundStart[0],$groundStart[0]+'
 int batchWalls=groundBatch?kernels.groundChunk(S.seed,X0,Z0,yG,ny,cols,hold,chs,ck,walls):0;
 if(!groundBatch||Live.VERIFY){')
$gen=$gen.Replace($oreOriginal,'} if(groundBatch){if(Live.VERIFY)kernels.verifyGroundChunk(ck,walls,wn);else wn=batchWalls;}
'+$oreReplacement)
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
# Sample rough island density in one call per intersecting column.
$isle=@($source | Where-Object { $_.Contains('if (isles.column(s, px, pz, true) == 0)') })
if($isle.Count -ne 1){throw 'Review island union'}
$gen=$gen.Replace($isle[0],'if(Live.VERIFY||!Live.NATIVE_LAND){
    if(Live.VERIFY)for(Isles.Isle s:isl)kernels.island.check(S.seed,isles,s,px,pz,Math.max(3,s.lo),Math.min(yTop,s.hi));
    '+$isle[0]+'
}else for(Isles.Isle s:isl){
    int lo=Math.max(3,s.lo),hi=Math.min(yTop,s.hi);
    if(kernels.island.evaluate(S.seed,isles,s,px,pz,lo,hi)==0)continue;
    double[] samples=kernels.island.out;
    isles.wet=samples[1];
    if(hi>=lo){isles.topAt=samples[3+3*(hi-lo)];isles.deepAt=samples[4+3*(hi-lo)];}
    for(int y=lo;y<=hi;y++){
        int j=2+3*(y-lo);
        double d=samples[j];
        if(d>raw[y]){
            raw[y]=d;
            if(d>0){sky[y]=true;ext[y]=false;of[y]=s;upA[y]=samples[j+1]-y-.5;inA[y]=samples[j+2];}
        }
    }
}')
# Classify terrestrial and floating island materials together.
$matFirst=[array]::FindIndex([string[]]$source,[Predicate[string]]{param($line) $line.Contains('int depth = 99, cv = STONE;')})
$matLast=[array]::FindIndex([string[]]$source,[Predicate[string]]{param($line) $line.Contains('Rng R = new Rng((int) (N.hash(ck.cx, ck.cz, 5)')})-2
if($matFirst -lt 0 -or $matLast-$matFirst -ne 19 -or $source[$matLast].Trim() -ne '}'){throw 'Review material stage extent'}
$matOriginal=$source[$matFirst..$matLast] -join "`n"
if(!$gen.Contains($matOriginal)){throw 'Original material stage not found'}
$matReplacement='int firstWall=wn; boolean classified=!S.ecology&&kernels.classify(S.seed,wx,wz,ci,yG,yTop,o,inH,raw,ext,sky,ck,of,upA,inA,isles.wet);
if(Live.VERIFY||!classified){'+$matOriginal+'}
if(classified)wn=kernels.applyMaterial(ck,ci,walls,firstWall,Live.VERIFY,wn);'
$gen=$gen.Replace($matOriginal,$matReplacement)
# Base climate and coast: retain original output in verification mode, and keep
# the production backend opt-in until seed compatibility is qualified.
$landSignature='Col land(double x, double z, Col o) {'
if(!$gen.Contains($landSignature)){throw 'Review base land adapter'}
$landAdapter='Col land(double x,double z,Col o){
    if(Live.VERIFY){Col result=originalLand(x,z,o); Kernels.land(this,x,z,result,true); return result;}
    if(Live.NATIVE_LAND){Kernels.land(this,x,z,o,false); return o;}
    return originalLand(x,z,o);
}
double localTrees(Col o){return BIO[o.surfaceBio<9?o.surfaceBio:o.surfaceBio-5][6]*S.style.trees;}
private Col originalLand(double x, double z, Col o) {'
$gen=$gen.Replace($landSignature,$landAdapter)
$tree='static void growTree(Tree t, Put p) {'
if(!$gen.Contains($tree)){throw 'Review Gen.growTree hook'}
$gen=$gen.Replace($tree,'static void growTree(Tree t, Put p) {
    // Sized trees belong to Grove, which has no kernel yet.
    if(t.height>0){originalGrowTree(t,p);return;}
    Kernels.Canopy tree=Kernels.canopy.get();
    int n=tree.draw(t);
    if(n<0){originalGrowTree(t,p);return;}
    int[] a=tree.output;
    if(tree.dense){
        if(Live.VERIFY){
            int[] cursor={0};
            originalGrowTree(t,new Put(){
                public void put(int x,int y,int z,int id){throw new AssertionError("Unexpected tree block");}
                public void dens(int x,int y,int z,int id,double d){
                    int i=cursor[0]; cursor[0]+=4;
                    if(i>=n*4||a[i]+t.x!=x||a[i+1]+t.y+1!=y||a[i+2]+t.z!=z||a[i+3]!=id)
                        throw new AssertionError("density order "+t.t+" "+i);
                    double value=tree.density[i/4];
                    if(!(Math.abs(value-d)<1e-9)||(value>0)!=(d>0)||Math.round(clamp(value,-1,1)*127)!=Math.round(clamp(d,-1,1)*127))
                        throw new AssertionError("density mismatch "+t.t+" "+value+" "+d);
                    p.dens(x,y,z,id,d);
                }
            });
            if(cursor[0]!=4*n)throw new AssertionError("density count "+t.t);
        }else{
            for(int i=0;i<n*4;i+=4)p.dens(t.x+a[i],t.y+1+a[i+1],t.z+a[i+2],a[i+3],tree.density[i/4]);
        }
        return;
    }
    if(Live.VERIFY){
        int[] cursor={0};
        originalGrowTree(t,(x,y,z,id)->{
            int i=cursor[0]; cursor[0]+=4;
            if(i>=4*n || a[i]+t.x!=x || a[i+1]+t.y+1!=y || a[i+2]+t.z!=z || a[i+3]!=id)
                throw new AssertionError("Gen.growTree "+t.t+" seed "+t.seed+" word "+i);
            p.put(x,y,z,id);
        });
        if(cursor[0]!=4*n)throw new AssertionError("tree length "+t.t);
    }else{
        for(int i=0;i<n*4;i+=4)p.put(t.x+a[i],t.y+1+a[i+1],t.z+a[i+2],a[i+3]);
    }
}
private static void originalGrowTree(Tree t, Put p) {')
$plants='plants(ck, X0, Z0, W, yTop, !chs.isEmpty());'
if(!$gen.Contains($plants)){throw 'Review Gen.plants stage'}
$gen=$gen.Replace($plants,'if(S.ecology){'+$plants+'}else{
    short[] plantsOut=Live.VERIFY?T.clone():T;
    kernels.plants(S.seed,X0,Z0,yTop,!chs.isEmpty(),plantsOut,cols);
    if(Live.VERIFY){
        '+$plants+'
        int mismatch=Arrays.mismatch(plantsOut,T);
        if(mismatch>=0)throw new AssertionError("plants "+X0+","+Z0+" index "+mismatch+" Java "+T[mismatch]+" Rust "+plantsOut[mismatch]);
    }
}')
$treeLast=[array]::FindIndex([string[]]$source,[Predicate[string]]{param($line) $line.Contains('growTree(t, put);')})
if($treeLast -lt 2 -or !$source[$treeLast-2].TrimStart().StartsWith('for (int dz = -1; dz <= 2; dz++)') -or !$source[$treeLast-1].Contains('if(!S.ecology || t.x+t.reach>=X0')){throw 'Review Gen.generate feature insertion'}
$trees=$source[($treeLast-2)..$treeLast] -join "`n"
if(!$gen.Contains($trees)){throw 'Original tree placement not found'}
$gen=$gen.Replace($trees,'{
    short[] blocks=Live.VERIFY?T.clone():T;
    byte[] density=Live.VERIFY?D.clone():D;
    for(int dz=-1;dz<=2;dz++)for(int dx=-1;dx<=2;dx++)
        for(Tree t:treesFor(ck.cx*2+dx,ck.cz*2+dz)){
            if(S.ecology&&(t.x+t.reach<X0||t.x-t.reach>=X0+CS||t.z+t.reach<Z0||t.z-t.reach>=Z0+CS))continue;
            if(t.height>0){
                kernels.flushTrees(X0,Z0,blocks,density);
                if(Live.VERIFY&&(!Arrays.equals(blocks,T)||!Arrays.equals(density,D)))
                    throw new AssertionError("Gen.growTree placement "+ck.cx+","+ck.cz);
                originalGrowTree(t,put);
                if(Live.VERIFY){System.arraycopy(T,0,blocks,0,T.length);System.arraycopy(D,0,density,0,D.length);}
            }else if(Kernels.Canopy.kind(t)<0){
                kernels.flushTrees(X0,Z0,blocks,density);
                if(Live.VERIFY)throw new AssertionError("Unported tree type "+t.t);
                originalGrowTree(t,put);
            }else{
                kernels.pushTree(X0,Z0,blocks,density,t);
                if(Live.VERIFY)originalGrowTree(t,put);
            }
        }
    kernels.flushTrees(X0,Z0,blocks,density);
    if(Live.VERIFY&&(!Arrays.equals(blocks,T)||!Arrays.equals(density,D)))
        throw new AssertionError("Gen.growTree placement "+ck.cx+","+ck.cz);
}')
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
# Keep the original ground loop intact for independent checks and overflow.
$adaptedMesh=$adaptedMesh.Replace("`r`n","`n")
$start='private void ground(int yMax) {'
$first='for (int cz = 0; cz < C; cz++) for (int cx = 0; cx < C; cx++) {'
$last='private final Buf gq = new Buf(1 << 13);'
if(!$adaptedMesh.Contains($start) -or !$adaptedMesh.Contains($first) -or !$adaptedMesh.Contains($last)){throw 'Review ground mesh anchors'}
$adaptedMesh=$adaptedMesh.Replace($start,'private Kernels.GroundScratch groundScratch;
'+$start)
$before='if(groundScratch==null)groundScratch=new Kernels.GroundScratch();
int nGround=groundScratch.prepare(R,RD,ED,yMax);
if(nGround>=0 && !Live.VERIFY){
    nativeGround(nGround);
    return;
}
'
$adaptedMesh=$adaptedMesh.Replace($first,$before+$first)
$call='VI[y + H * (cx + C * cz)] = V('
if(!$adaptedMesh.Contains($call)){throw 'Review surface verification anchor'}
$adaptedMesh=$adaptedMesh.Replace($call,'if(Live.VERIFY)groundScratch.verify(y+H*(cx+C*cz),px,py,pz,nx,ny,nz); '+$call)
$end=$adaptedMesh.IndexOf($last)
$end=$adaptedMesh.LastIndexOf('}', $end)
$after='
    if(Live.VERIFY && nGround>=0){
        groundScratch.finishVerify();
        int[] packed=v.out(), tris=si.out(), patches=gq.out();
        float[] coords=Arrays.copyOf(vf,6*nGround);
        Arrays.fill(VI,-1);
        v.n=si.n=gq.n=0;
        nativeGround(nGround);
        int diff=Arrays.mismatch(packed,0,packed.length,v.a,0,v.n);
        if(diff>=0)throw new AssertionError("ground packed word "+diff);
        if(!Arrays.equals(coords,0,coords.length,vf,0,nGround*6))throw new AssertionError("ground coordinates");
        if(!Arrays.equals(tris,0,tris.length,si.a,0,si.n))throw new AssertionError("ground indices");
        if(!Arrays.equals(patches,0,patches.length,gq.a,0,gq.n))throw new AssertionError("grass patches");
    }
}
private void nativeGround(int n){
    if(v.n!=0||si.n!=0||stand!=0||scale!=1024)throw new AssertionError("ground emission order");
    gq.n=0; v.need(n*7); si.need(n*18); gq.need(n*4);
    if(vf.length<n*6)vf=new float[n*6];
    groundScratch.ground(R,sky,warm,cool,tints,ED,VI,v.a,vf,si.a,gq.a);
    v.n=n*7; si.n=groundScratch.sizes[0]; gq.n=groundScratch.sizes[1];
'
$adaptedMesh=$adaptedMesh.Insert($end,$after)

$objects='private void objects(int X0, int Z0, int yMax) {'
if(!$adaptedMesh.Contains($objects)){throw 'Review object adapter'}
$adaptedMesh=$adaptedMesh.Replace($objects,$objects+' refreshCubeRules();')
$cube='private void fullCube(int x, int y, int z, int i, int id, int[] F, int col, double em, int seed) {'
if(!$adaptedMesh.Contains($cube)){throw 'Review fullCube adapter'}
$adaptedMesh=$adaptedMesh.Replace($cube,'private static final byte[] cubeRules=new byte[256];
private static void refreshCubeRules(){
    for(int la=0;la<TURNS.length;la++){
        boolean flip=la!=X_LOGTOP && !(la>=X_BARK_OAK && la<=X_BARK_ANCIENT)
          && !(la>=X_P_OAK && la<=X_MARBLE) && la!=X_THATCH && la!=X_PLASTER && la!=X_WOOL && la!=X_ROOF && la!=X_COBBLE;
        cubeRules[la]=(byte)(TURNS[la]?2:flip?1:0);
    }
}
'+$cube+'
    if(!Live.VERIFY){
        Buf dest=id==GLASS?ci:cur;
        int base=v.n/7;
        v.need(24*7); dest.need(36); gq.need(4);
        if(vf.length<(base+24)*6)vf=Arrays.copyOf(vf,vf.length*2);
        int counts=Kernels.cube(i,id,seed,col,em,(CUBIC?1:0)|(shallow?2:0),base,F,cubeRules,
            R,sky,warm,cool,v.a,vf,dest.a,dest.n,gq.a,gq.n);
        int faces=counts&255;
        dest.n+=faces*6; v.n+=faces*28; gq.n+=counts>>>8;
        return;
    }')
# CP32: port detail generation without changing original source or LOD order.
$grassSignature='private void grass(Chunk me) {'
if(!$adaptedMesh.Contains($grassSignature)){throw 'Review grass adapter'}
$adaptedMesh=$adaptedMesh.Replace($grassSignature,'private void grass(Chunk me){
    if(scale!=1024)throw new AssertionError("grass scale");
    int cap=Math.multiplyExact(gq.n,TUFTS);
    if(Live.VERIFY){
        int start=g.n; int[] checked=new int[cap];
        int n=Kernels.grass(me.cx,me.cz,CUBIC,v.a,v.n,vf,gq.a,gq.n,checked,0);
        originalGrass(me);
        if(!Arrays.equals(checked,0,n,g.a,start,g.n))throw new AssertionError("grass detail mismatch");
    }else{
        g.need(cap);
        g.n+=Kernels.grass(me.cx,me.cz,CUBIC,v.a,v.n,vf,gq.a,gq.n,g.a,g.n);
    }
}
private void originalGrass(Chunk me){')
$leafLines=@($meshLines | Where-Object { $_.Contains('shuffled so distant chunks') -or $_.Contains('for (int i = l.n / 5 - 1;') })
if($leafLines.Count -ne 2){throw 'Review leaf order adapter'}
$leafOriginal=($leafLines -join "`n").Trim()
if(!$adaptedMesh.Contains($leafOriginal)){throw 'Leaf order anchor missing'}
$adaptedMesh=$adaptedMesh.Replace($leafOriginal,'if(Live.VERIFY){
    int[] checked=l.out(); Kernels.shuffleLeaves(me.cx,me.cz,checked,checked.length);
    '+$leafOriginal+'
    if(!Arrays.equals(checked,0,checked.length,l.a,0,l.n))throw new AssertionError("leaf order mismatch");
}else Kernels.shuffleLeaves(me.cx,me.cz,l.a,l.n);')
$waterLines=@($meshLines | Where-Object { $_.Contains('float lv = LV[d] = ck[k].surface(q)') })
if($waterLines.Count -ne 1){throw 'Review water metadata adapter'}
$waterOriginal=$waterLines[0].Trim()
if(!$adaptedMesh.Contains($waterOriginal)){throw 'Water metadata anchor missing'}
$adaptedMesh=$adaptedMesh.Replace($waterOriginal,'Kernels.waterTile(k,ck[k],LV,FX,FZ,FO);
if(Live.VERIFY){
    float[] lvCheck=LV.clone(),fxCheck=FX.clone(),fzCheck=FZ.clone(),foCheck=FO.clone();
    '+$waterOriginal+'
    if(!Arrays.equals(lvCheck,LV)||!Arrays.equals(fxCheck,FX)||!Arrays.equals(fzCheck,FZ)||!Arrays.equals(foCheck,FO))throw new AssertionError("water metadata mismatch");
}')
# CP34: batch surface preparation and fluid mask once per mesh pass. The
# original surface emitter remains available in verification mode.
$maskLines=@($meshLines | Where-Object { $_.Contains('byte[] hasW = new byte[H];') })
if($maskLines.Count -ne 1){throw 'Review fluid mask adapter'}
$maskOriginal=$maskLines[0].Trim()
if(!$adaptedMesh.Contains($maskOriginal)){throw 'Fluid mask anchor missing'}
$adaptedMesh=$adaptedMesh.Replace($maskOriginal,'Kernels.waterSurfaces(CUBIC,R,RD,top,LV,FX,FZ,FO,waterPrepared,fluidPrepared);
        Kernels.waterEmit(R,sky,warm,cool,waterPrepared,waterWords,waterCoords,waterLast);
        byte[] hasW=fluidPrepared;
        if(Live.VERIFY){
            '+$maskOriginal.Replace('byte[] hasW','byte[] originalMask').Replace('hasW[y]','originalMask[y]')+'
            if(!Arrays.equals(originalMask,hasW))throw new AssertionError("fluid mask mismatch");
        }')
$surfaceSignature='private void surface(int x, int z) {'
if(!$adaptedMesh.Contains($surfaceSignature)){throw 'Review water surface adapter'}
$adaptedMesh=$adaptedMesh.Replace($surfaceSignature,'private final double[] waterPrepared=new double[CS*CS*16];
private final byte[] fluidPrepared=new byte[H];
private final int[] waterWords=new int[CS*CS*28];
private final float[] waterCoords=new float[CS*CS*24];
private final double[] waterLast=new double[CS*CS*3];
private void surface(int x,int z){
    int column=x+z*CS,o=column*16,base=v.n/7;
    if(scale!=1024||stand!=0)throw new AssertionError("water packing state");
    if(Live.VERIFY){
        int before=v.n,idx=wi.n;originalSurface(x,z);
        if((v.n!=before)!=(waterPrepared[o]!=0))throw new AssertionError("water surface presence mismatch");
        if(v.n!=before){
            if(v.n-before!=28||wi.n-idx!=6||!Arrays.equals(v.a,before,v.n,waterWords,column*28,column*28+28)||!Arrays.equals(vf,base*6,base*6+24,waterCoords,column*24,column*24+24))throw new AssertionError("water vertex mismatch "+x+","+z);
            int[] order={0,1,2,0,2,3};for(int k=0;k<6;k++)if(wi.a[idx+k]!=base+order[k])throw new AssertionError("water index mismatch");
            if(Double.doubleToRawLongBits(ls)!=Double.doubleToRawLongBits(waterLast[column*3])||Double.doubleToRawLongBits(lw)!=Double.doubleToRawLongBits(waterLast[column*3+1])||Double.doubleToRawLongBits(lc)!=Double.doubleToRawLongBits(waterLast[column*3+2]))throw new AssertionError("water light state mismatch");
        }
        return;
    }
    if(waterPrepared[o]==0)return;
    v.need(28);if(vf.length<(base+4)*6)vf=Arrays.copyOf(vf,Math.max(vf.length*2,(base+4)*6));
    System.arraycopy(waterWords,column*28,v.a,v.n,28);System.arraycopy(waterCoords,column*24,vf,base*6,24);v.n+=28;
    ls=waterLast[column*3];lw=waterLast[column*3+1];lc=waterLast[column*3+2];
    Buf keep=cur;cur=wi;quad(base,base+1,base+2,base+3);cur=keep;
}
private void originalSurface(int x, int z) {')
$surfaceAnchor='double nx = (h[0] + h[3] - h[1] - h[2]) / 2'
if(!$adaptedMesh.Contains($surfaceAnchor)){throw 'Review water surface verification anchor'}
$adaptedMesh=$adaptedMesh.Replace($surfaceAnchor,'if(Live.VERIFY){int base=(x+z*CS)*16;for(int k=0;k<4;k++){
    int j=base+k*4; if(Double.doubleToRawLongBits(h[k])!=Double.doubleToRawLongBits(waterPrepared[j]) ||
        Double.doubleToRawLongBits(u[k*3])!=Double.doubleToRawLongBits(waterPrepared[j+1]) ||
        Double.doubleToRawLongBits(u[k*3+1])!=Double.doubleToRawLongBits(waterPrepared[j+2]) ||
        Double.doubleToRawLongBits(u[k*3+2])!=Double.doubleToRawLongBits(waterPrepared[j+3]))throw new AssertionError("water surface mismatch at "+x+","+z+" corner "+k);
}} '+$surfaceAnchor)
# CP35: finish geometry with exact output arrays; original MeshWriter stays
# unchanged and runs independently in verification mode.
$finishAnchor='MeshData out = finish(); out.light = lt; return out;'
if(!$adaptedMesh.Contains($finishAnchor)){throw 'Review mesh finalization adapter'}
$adaptedMesh=$adaptedMesh.Replace($finishAnchor,'MeshData out = nativeFinish(); out.light = lt; return out;')
$finishSignature='private void ground(int yMax) {'
if(!$adaptedMesh.Contains($finishSignature)){throw 'Review mesh finalization helper anchor'}
$adaptedMesh=$adaptedMesh.Replace($finishSignature,'private final Kernels.MeshFinish meshFinish=new Kernels.MeshFinish();
private MeshData nativeFinish(){
    if(!parts)return finish();
    MeshData m=meshFinish.finish(shallow,v,si,ci,wi,g,l);
    if(Live.VERIFY){MeshData original=finish();Kernels.MeshFinish.verify(m,original);return original;}
    return m;
}
private void ground(int yMax) {')
[IO.File]::WriteAllText((Join-Path (Get-Location).Path "$dir/Mesher.java"), $adaptedMesh, $utf8)
# Rivers.shape uses the vanilla sorted tile. Leave source tracing and joins
# unchanged. New floating point code stays on the candidate path.
$rivers=Get-Content -Raw -Encoding UTF8 src/hp/Rivers.java
# Native-base cold drainage cache blocks: preserve original jitter, narrowing
# and cache insertion order. The default and scalar diagnostic paths stay unchanged.
$heightLoop='for (int q = 0; q < b.length; q++) { int x = bi * BLOCK + q % BLOCK, z = bj * BLOCK + q / BLOCK; gen.land(px(x, z), pz(x, z), hc); b[q] = (float) hc.h; }'
if(!$rivers.Contains($heightLoop)){throw 'Review drainage cache block anchor'}
$rivers=$rivers.Replace('private float[] lastBlock;','private float[] lastBlock, verifyHeightBlock;')
$rivers=$rivers.Replace($heightLoop,'if(Live.NATIVE_LAND&&Live.COLUMN_BATCH&&!Live.VERIFY){Kernels.drainageHeights(gen,bi,bj,b);}else{
'+$heightLoop+'
if(Live.VERIFY&&Live.NATIVE_LAND&&Live.COLUMN_BATCH){
    if(verifyHeightBlock==null)verifyHeightBlock=new float[BLOCK*BLOCK];
    Kernels.drainageHeights(gen,bi,bj,verifyHeightBlock);
    if(!Arrays.equals(b,verifyHeightBlock))throw new AssertionError("drainage block mismatch "+bi+","+bj+" index "+Arrays.mismatch(b,verifyHeightBlock));
}
}')
# CP40: bounded worker-only caches, and reusable native priority-flood search.
$cacheDecl='final ConcurrentHashMap<Long, float[]> heights = new ConcurrentHashMap<>(); final ConcurrentHashMap<Long, Edge> edges = new ConcurrentHashMap<>();'
$cacheDecl2='final ConcurrentHashMap<Long, List<Seg>> rivers = new ConcurrentHashMap<>(); final ConcurrentHashMap<Long, Seg[]> tiles = new ConcurrentHashMap<>();'
if(!$rivers.Contains($cacheDecl) -or !$rivers.Contains($cacheDecl2)){throw 'Review original drainage cache declarations'}
$rivers=$rivers.Replace($cacheDecl,'final Map<Long,float[]> heights=DrainageCache.bounded(256); final Map<Long,Edge> edges=DrainageCache.bounded(32768);')
$rivers=$rivers.Replace($cacheDecl2,'final Map<Long,List<Seg>> rivers=DrainageCache.bounded(1024); final java.util.concurrent.ConcurrentHashMap<Long,java.util.concurrent.FutureTask<List<Seg>>> tracing=new java.util.concurrent.ConcurrentHashMap<>(); final Map<Long,Seg[]> tiles=DrainageCache.bounded(512);')
$next='private Edge next(int i, int j) {'
if(!$rivers.Contains($next)){throw 'Review original priority-flood entry point'}
$rivers=$rivers.Replace($next,'private int[] drainageWords;
private Edge next(int i,int j){
    if(!Live.NATIVE_LAND||!Live.NATIVE_DRAINAGE)return originalNext(i,j);
    long key=Chunk.key(i,j); Edge known=D.edges.get(key);if(known!=null)return known;
    if(drainageWords==null)drainageWords=new int[Kernels.DRAINAGE_WORDS];
    Kernels.drainageNext(gen,i,j,drainageWords);
    Edge candidate=new Edge();candidate.flooded=drainageWords[1];candidate.to=Chunk.key(drainageWords[2],drainageWords[3]);candidate.end=candidate.to==key;
    if(!candidate.end)candidate.cells=Arrays.copyOfRange(drainageWords,5,5+2*drainageWords[4]);
    if(Live.VERIFY){
        Edge original=originalNext(i,j);
        if(original.to!=candidate.to||original.end!=candidate.end||original.flooded!=candidate.flooded||!Arrays.equals(original.cells,candidate.cells))
            throw new AssertionError("native drainage edge mismatch "+i+","+j);
        return original;
    }
    D.edges.put(key,candidate);return candidate;
}
private Edge originalNext(int i, int j) {')
# Select all potential spring grid points using the same canonical eligibility rules.
# Candidate trace success is still decided by the unchanged original tracing loop.
$springStart='        double tx = 0, tz = 0, th = 0;'
$springEnd='            // resting points and the ways between them'
$sa=$rivers.IndexOf($springStart); $sb=$rivers.IndexOf($springEnd,$sa)
if($sa -lt 0 -or $sb -lt $sa){throw 'Review original spring selection anchors'}
$springLoop=@'
        prepareSprings(gx,gz);
        spring: for(int springIndex=0;springIndex<springWords[0];springIndex++){
            int i=springWords[1+2*springIndex],j=springWords[2+2*springIndex];
'@
$rivers=$rivers.Substring(0,$sa)+$springLoop+"`n"+$rivers.Substring($sb)
$trace='private List<Seg> trace(int gx, int gz) {'
if(!$rivers.Contains($trace)){throw 'Review trace adapter anchor'}
$springMethods=@'
private int[] springWords,springVerify;
private void prepareSprings(int gx,int gz){
    if(springWords==null)springWords=new int[Kernels.SPRING_WORDS];
    if(!Live.NATIVE_LAND||!Live.NATIVE_DRAINAGE){originalSprings(gx,gz,springWords);return;}
    Kernels.springCandidates(gen,gx,gz,springWords);
    if(Live.VERIFY){
        if(springVerify==null)springVerify=new int[Kernels.SPRING_WORDS];
        originalSprings(gx,gz,springVerify);
        if(springWords[0]!=springVerify[0]||!Arrays.equals(springWords,0,1+2*springWords[0],springVerify,0,1+2*springVerify[0]))
            throw new AssertionError("spring candidate mismatch "+gx+","+gz);
    }
}
private void originalSprings(int gx,int gz,int[] out){
    int count=0;
        double tx = 0, tz = 0, th = 0; for (int q = 0; q < 14; q++) { double x = (gx + N.hash(gx * 16 + q, gz, 815)) * SPRINGS, z = (gz + N.hash(gx, gz * 16 + q, 816)) * SPRINGS; gen.land(x, z, hc); if (hc.mm > .3 && hc.h > SEA + 60 && hc.h < SEA + 260 && hc.h > th) { th = hc.h; tx = x; tz = z; } } // melt water high in the mountains
        for (int t = th > 0 ? -1 : 0; t < 3; t++) {
            double x = t < 0 ? tx : (gx + N.hash(gx, gz, 810 + t)) * SPRINGS, z = t < 0 ? tz : (gz + N.hash(gx, gz, 820 + t)) * SPRINGS; int i = (int) Math.round(x / STEP), j = (int) Math.round(z / STEP); gen.land(px(i, j), pz(i, j), hc);
            if (hc.h < SEA + 9 || hc.land < .98 || hc.h > SEA + 280) continue; double wet = gen.S.style.wet * (hc.wd > .4 ? .10 : hc.bio == 7 ? .30 : hc.bio == 5 ? .34 : .74); if (t >= 0 && N.hash(gx, gz, 830 + t) > wet) break;
            out[1+2*count]=i;out[2+2*count]=j;count++;
        }
        out[0]=count;
}
'@
$rivers=$rivers.Replace($trace,$springMethods+"`n"+$trace)
# CP46: isolate ordered path discovery and smoothing. Keep exact original
# statements for an independent oracle and the scalar diagnostic switch.
$pathStart='            // resting points and the ways between them'
$pathEnd='            // where the land drops a lot over a short way'
$pathMethod='private List<Seg> trace(int gx, int gz) {'
$pathEdge='private static final class Edge {'
$da=$rivers.IndexOf($pathStart)
if($da -lt 0){throw 'Review river path start anchor'}
$db=$rivers.IndexOf($pathEnd,$da)
if($db -lt $da -or !$rivers.Contains($pathMethod) -or !$rivers.Contains($pathEdge)){throw 'Review river path anchors'}
$pathOriginal=$rivers.Substring($da,$db-$da)
$pathOriginal=$pathOriginal.Replace('continue spring;','return null;').Replace('N.hash(','terrain.hash(')
foreach($call in 'px','pz','height','next'){$pathOriginal=$pathOriginal.Replace(($call+'('),('terrain.'+$call+'('))}
$pathReplacement=@'
            RiverPath.Result path=tracePath(i,j);
            if(path==null)continue spring;
            ArrayList<double[]> pts=path.pts(),lakes=path.lakes();
            ArrayList<Long> ids=path.ids();ArrayList<Double> level=path.level();double[] len=path.len();
'@
$rivers=$rivers.Substring(0,$da)+$pathReplacement+"`n"+$rivers.Substring($db)
$pathDispatch=@'
private final RiverPath pathBuilder=new RiverPath();
private final RiverPath.Terrain pathTerrain=new RiverPath.Terrain(){
    public double px(int i,int j){return Rivers.this.px(i,j);}
    public double pz(int i,int j){return Rivers.this.pz(i,j);}
    public double height(int i,int j){return Rivers.this.height(i,j);}
    public Edge next(int i,int j){return Rivers.this.next(i,j);}
    public double hash(int i,int j,int salt){return N.hash(i,j,salt);}
};
private RiverPath.Result tracePath(int i,int j){
    if(RiverTileAssembly.SCALAR)return tracePathScalar(pathTerrain,i,j);
    RiverPath.Result expected=Live.VERIFY?tracePathScalar(pathTerrain,i,j):null;
    RiverPath.Result actual=pathBuilder.build(pathTerrain,i,j);
    if(Live.VERIFY)RiverPath.verify(expected,actual);
    return actual;
}
'@
$rivers=$rivers.Replace($pathEdge,'static final class Edge {')
$rivers=$rivers.Replace($pathMethod,($pathDispatch+"`n    static RiverPath.Result tracePathScalar(RiverPath.Terrain terrain,int i,int j){`n"+$pathOriginal+"`n        return new RiverPath.Result(pts,lakes,ids,level,len,run);`n    }`n"+$pathMethod))
# CP42: original waterfall/gorge planning, native-base candidate only. Keep
# Java's Math.hypot polyline lengths and segment emission unchanged.
$profileStart='            int nodes = level.size();'
$profileEnd='            double gone = 0; Seg cliff = null;'
$pa=$rivers.IndexOf($profileStart); $pb=$rivers.IndexOf($profileEnd,$pa)
if($pa -lt 0 -or $pb -lt $pa){throw 'Review river profile anchors'}
$profileOriginal=$rivers.Substring($pa,$pb-$pa)
$profileDecl='int nodes = level.size(); double[] great = new double[nodes], wide = new double[nodes], along = new double[nodes];'
if(!$profileOriginal.Contains($profileDecl)){throw 'Review river profile declarations'}
$profileLoop=$profileOriginal.Replace($profileDecl,'')
$profileNative=@'
            int nodes = level.size(); double[] great = new double[nodes], wide = new double[nodes], along = new double[nodes];
            boolean nativeProfile=Live.NATIVE_LAND&&Live.NATIVE_DRAINAGE&&nodes<=Kernels.RIVER_PROFILE_MAX;
            double[] candidateLevel=null,candidateGreat=null,candidateWide=null,candidateAlong=null;
            if(nativeProfile){
                long[] profileIds=new long[nodes];candidateLevel=new double[nodes];candidateGreat=Live.VERIFY?new double[nodes]:great;candidateWide=Live.VERIFY?new double[nodes]:wide;candidateAlong=Live.VERIFY?new double[nodes]:along;
                for(int k=0;k<nodes;k++){profileIds[k]=ids.get(k);candidateLevel[k]=level.get(k);}
                Kernels.riverProfile(gen.S.seed,profileIds,len,candidateLevel,candidateGreat,candidateWide,candidateAlong);
            }
            if(!nativeProfile||Live.VERIFY){
'@
$profileFinish=@'
                if(nativeProfile){
                    for(int k=0;k<nodes;k++)if(Double.doubleToLongBits(level.get(k))!=Double.doubleToLongBits(candidateLevel[k]))throw new AssertionError("river profile level "+k);
                    if(!Arrays.equals(great,candidateGreat)||!Arrays.equals(wide,candidateWide)||!Arrays.equals(along,candidateAlong))throw new AssertionError("river profile arrays");
                }
            }else{
                for(int k=0;k<nodes;k++)level.set(k,candidateLevel[k]);
                great=candidateGreat;wide=candidateWide;along=candidateAlong;
            }
'@
$rivers=$rivers.Substring(0,$pa)+$profileNative+"`n"+$profileLoop+"`n"+$profileFinish+"`n"+$rivers.Substring($pb)
# CP43: emit the ordered segment batch; retain exact Java fallback and oracle.
$segmentStart='            double gone = 0; Seg cliff = null;'
$segmentEnd='            for (double[] k : lakes)'
$sa=$rivers.IndexOf($segmentStart);$sb=$rivers.IndexOf($segmentEnd,$sa)
if($sa -lt 0 -or $sb -lt $sa){throw 'Review river segment anchors'}
$segmentOriginal=$rivers.Substring($sa,$sb-$sa)
$segmentNative=@'
            List<Seg> candidateSegments=null;
            if(Live.NATIVE_LAND&&Live.NATIVE_DRAINAGE)candidateSegments=segmentEmitter.emit(N,id,pts,ids,level,len,great,wide);
            if(candidateSegments==null||Live.VERIFY){
'@
$segmentFinish=@'
                if(candidateSegments!=null)RiverSegments.verify(out,candidateSegments);
            }else out.addAll(candidateSegments);
'@
$rivers=$rivers.Substring(0,$sa)+$segmentNative+"`n"+$segmentOriginal+"`n"+$segmentFinish+"`n"+$rivers.Substring($sb)
$rivers=$rivers.Replace('private final Gen gen;','private final RiverSegments segmentEmitter=new RiverSegments(); private final Gen gen;')
# Cache completed traces with an order-preserving spatial index. The original
# exact segment predicate still runs for every candidate in intersecting groups.
$riverTrace='D.rivers.computeIfAbsent(key, k -> trace(gx, gz))'
$riverScan='for (Seg s : river(i, j)) { double r = s.w; if (Math.max(s.x0, s.x1) + r < x0 || Math.min(s.x0, s.x1) - r > x1 || Math.max(s.z0, s.z1) + r < z0 || Math.min(s.z0, s.z1) - r > z1) continue; all.add(s); }'
if(!$rivers.Contains($riverTrace) -or !$rivers.Contains($riverScan)){throw 'Review river index anchors'}
$rivers=$rivers.Replace($riverTrace,'DrainageCache.once(D.rivers, D.tracing, key, () -> new RiverIndex(trace(gx, gz)))')
$rivers=$rivers.Replace($riverScan,'RiverIndex.append(river(i,j),all,x0,z0,x1,z1);')
# CP45: isolate original lake/level finalization before trace publication.
$finishStart='            for (double[] k : lakes) {'
$finishEnd='out.add(s); break;'
$finishMethod='    /** All rivers that rise near a place. For tests and the map. */'
$fa=$rivers.IndexOf($finishStart)
if($fa -lt 0){throw 'Review original river lake start anchor'}
$fb=$rivers.IndexOf($finishEnd,$fa)
if($fb -lt $fa -or !$rivers.Contains($finishMethod)){throw 'Review original river lake finish anchors'}
$fb=$fb+('out.add(s);').Length
$finishOriginal=$rivers.Substring($fa,$fb-$fa)
$finishReplacement=@'
            if(RiverTileAssembly.SCALAR)finishTraceScalar(out,lakes,ids,pts,level,id);
            else if(Live.VERIFY){
                ArrayList<Seg> expected=RiverTraceFinish.copy(out);
                finishTraceScalar(expected,lakes,ids,pts,level,id);
                RiverTraceFinish.finish(out,lakes,ids,pts,level,id);
                RiverTraceFinish.verify(expected,out);
            }else RiverTraceFinish.finish(out,lakes,ids,pts,level,id);
'@
$rivers=$rivers.Substring(0,$fa)+$finishReplacement+"`n"+$rivers.Substring($fb)
$rivers=$rivers.Replace($finishMethod,('    static void finishTraceScalar(ArrayList<Seg> out,List<double[]> lakes,List<Long> ids,List<double[]> pts,List<Double> level,int id){'+"`n"+$finishOriginal+"`n    }`n"+$finishMethod))
# CP45: isolate tile finalization; keep the original scalar owner and join
# statements as the independent verification and diagnostic reference.
$tileDecl='ArrayList<Seg> all = new ArrayList<>(); HashMap<Long, Seg> best = new HashMap<>();'
$tileStart='            for (Seg s : all) { Seg b = best.get(s.edge);'
$tileEnd=' t = all.toArray(new Seg[0]);'
$tileMethod='    /** A side stream that arrives high above the river it joins gets a fall of its own. */'
$ta=$rivers.IndexOf($tileStart)
if($ta -lt 0){throw 'Review river tile start anchor'}
$tb=$rivers.IndexOf($tileEnd,$ta)
if(!$rivers.Contains($tileDecl) -or $ta -lt 0 -or $tb -lt $ta -or !$rivers.Contains($tileMethod)){throw 'Review original river tile finalization anchors'}
$tileOriginal=$rivers.Substring($ta,$tb-$ta)
$tileReplacement=@'
            if(RiverTileAssembly.SCALAR)finishTileScalar(all);
            else if(Live.VERIFY){
                ArrayList<Seg> input=new ArrayList<>(all),expected=new ArrayList<>(all);
                finishTileScalar(expected);
                RiverTileAssembly.finish(all);
                RiverTileAssembly.verify(input,expected,all);
            }else RiverTileAssembly.finish(all);
'@
$rivers=$rivers.Substring(0,$ta)+$tileReplacement+"`n"+$rivers.Substring($tb)
$rivers=$rivers.Replace($tileDecl,'ArrayList<Seg> all = new ArrayList<>();')
$rivers=$rivers.Replace($tileMethod,('    static void finishTileScalar(ArrayList<Seg> all){ HashMap<Long,Seg> best=new HashMap<>();'+"`n"+$tileOriginal+"`n    }`n"+$tileMethod))
$shape='void shape(double x, double z, Gen.Col o) {'
if(!$rivers.Contains($shape)){throw 'Review Rivers.shape adapter'}
$rivers=$rivers.Replace($shape,'private final Kernels.RiverTile riverTile=new Kernels.RiverTile();
void shapeGrid(int x0,int z0,Gen.Col[] cols,double[] base){
    for(Gen.Col o:cols)Gen.dry(o);
    for(int j=0;j<GridRows.WIDTH;j++)for(int i=0;i<GridRows.WIDTH;){
        int end=GridRows.end(x0,i,TILE),start=i+j*GridRows.WIDTH,active=i;
        while(active<end&&cols[active+j*GridRows.WIDTH].land<=.02)active++;
        if(active<end){
            Seg[] segments=near(GridRows.coordinate(x0,active),GridRows.coordinate(z0,j));
            if(segments.length!=0)riverTile.sampleGrid(gen.S.seed,x0,z0,start,end-i,segments,base,cols);
        }
        i=end;
    }
}
void shape(double x,double z,Gen.Col o){
    if(!Live.VERIFY&&!Live.NATIVE_LAND){originalShape(x,z,o);return;}
    Gen.dry(o);
    Seg[] segments=near(x,z);
    if(segments.length==0)return;
    riverTile.sample(gen.S.seed,x,z,o,segments);
    if(Live.VERIFY){originalShape(x,z,o);riverTile.verify(x,z,o);}
    else riverTile.apply(o);
}
private void originalShape(double x,double z,Gen.Col o){')
[IO.File]::WriteAllText((Join-Path (Get-Location).Path "$dir/Rivers.java"), $rivers, $utf8)
javac -encoding UTF-8 -d $dir -cp 'out;out-test;lib/*' native/Live.java native/EditRequest.java native/Kernels.java native/CollisionTables.java native/GridRows.java native/DrainageCache.java native/RiverSegments.java native/RiverIndex.java native/RiverTileAssembly.java native/RiverTraceFinish.java native/RiverPath.java "$dir/Gen.java" "$dir/Mesher.java" "$dir/Rivers.java"
if ($LASTEXITCODE) { throw 'Generator bridge compilation failed' }



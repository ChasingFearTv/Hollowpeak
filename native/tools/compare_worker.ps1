# Windows PowerShell 5.1 or PowerShell 7. Compare the complete HPL9 stream including edits and mesh order.
param([int]$Seed=5,[switch]$Cubic,[switch]$NativeBase,[switch]$CheckColumnGround,[switch]$CheckScalarColumns,[switch]$CheckScalarDrainage,[string]$Bridge='native/target/bridge',[switch]$CheckScalarRiverFinish,[ValidateSet('CLASSIC','FRONTIER','ECOLOGY')][string]$Generation='ECOLOGY')
$ErrorActionPreference='Stop'
$root=(Resolve-Path "$PSScriptRoot/../..").Path
$dir=Join-Path $root 'native/target/worker-check'
New-Item -ItemType Directory -Force -Path $dir | Out-Null
function Write-Number($pipe,[int]$value){
    $pipe.Write([Net.IPAddress]::HostToNetworkOrder($value))
}
function Measure-Worker([string]$name,[string]$cp,[bool]$verify,[bool]$columnGround=$false,[bool]$scalarColumns=$false,[bool]$scalarDrainage=$false,[bool]$scalarRiverFinish=$false){
    $info=[Diagnostics.ProcessStartInfo]::new('java')
    $info.WorkingDirectory=$root
    $info.UseShellExecute=$false
    $info.CreateNoWindow=$true
    $info.RedirectStandardInput=$true
    $info.RedirectStandardOutput=$true
    $arguments=@('-Xmx2g','--enable-native-access=ALL-UNNAMED',"-Dhp.verify=$($verify.ToString().ToLowerInvariant())","-Dcubic=$($Cubic.IsPresent.ToString().ToLowerInvariant())","-Dhp.nativeLand=$($NativeBase.IsPresent.ToString().ToLowerInvariant())","-Dhp.generation=$Generation","-Dhp.columnGround=$($columnGround.ToString().ToLowerInvariant())","-Dhp.scalarColumns=$($scalarColumns.ToString().ToLowerInvariant())","-Dhp.scalarDrainage=$($scalarDrainage.ToString().ToLowerInvariant())","-Dhp.scalarRiverFinish=$($scalarRiverFinish.ToString().ToLowerInvariant())",'-Dhp.made=test-home/made','-cp',$cp,'hp.Live',"$Seed",'false')
    # The classpath is relative to WorkingDirectory. Quote the entire argument
    # for PowerShell 5.1 / .NET Framework, which lacks ArgumentList.
    $info.Arguments=($arguments | ForEach-Object { '"'+$_+'"' }) -join ' '

    $path=Join-Path $dir "$name.hpl"
    $out=[IO.File]::Create($path)
    $proc=$null
    try{
        $proc=[Diagnostics.Process]::Start($info)
        $copy=$proc.StandardOutput.BaseStream.CopyToAsync($out)
        $pipe=[IO.BinaryWriter]::new($proc.StandardInput.BaseStream)
        # Original, modified center plus neighbour halo, empty snapshot restores original, negative coordinates.
        $id=0
        foreach($request in @(@(65,58,0),@(65,58,1),@(65,58,0),@(66,58,0),@(-4,-5,0),@(150,-122,0),@(-310,262,0))){
            Write-Number $pipe $id;$id++
            Write-Number $pipe $request[0]
            Write-Number $pipe $request[1]
            for($k=0;$k -lt 9;$k++){
                if($request[2] -and $k -in 4,5){
                    Write-Number $pipe 2
                    $x=if($k -eq 4){31}else{0}
                    foreach($y in 159,160){
                        Write-Number $pipe (512*($x+16*32)+$y)
                        $block=if($y -eq 159){80}else{0}
                        $pipe.Write([Net.IPAddress]::HostToNetworkOrder([int16]$block))
                    }
                }else{Write-Number $pipe 0}
            }
        }
        $pipe.Dispose()
        if(!$proc.WaitForExit(180000)){throw "$name timed out"}
        $copy.GetAwaiter().GetResult() | Out-Null
        if($proc.ExitCode -ne 0 -or !$out.Length){throw "$name failed ($($proc.ExitCode))"}
    }finally{
        $out.Dispose()
        if($proc){if(!$proc.HasExited){$proc.Kill()};$proc.Dispose()}
    }
    # Blocks.look uses an exact lowercase "false" test. Check the actual
    # negotiated mode in HPL9 independently of command-line formatting.
    $reader=[IO.BinaryReader]::new([IO.File]::OpenRead($path))
    try{
        if([Text.Encoding]::ASCII.GetString($reader.ReadBytes(4)) -ne 'HPL9'){throw 'Unexpected protocol'}
        $reader.BaseStream.Position=12+256
        $groups=[Net.IPAddress]::NetworkToHostOrder($reader.ReadInt32())
        for($g=0;$g -lt $groups;$g++){
            $length=[Net.IPAddress]::NetworkToHostOrder($reader.ReadInt16())
            $reader.BaseStream.Position+=24*$length
        }
        $reader.BaseStream.Position+=65536*2
        if($reader.ReadBoolean() -ne $Cubic.IsPresent){throw 'Unexpected terrain mode'}
        # Compare the complete first and third packet within each worker.
        # The third request explicitly omits the previous edits; cache history
        # must not affect the returned chunk or mesh. Stream through the other
        # packet sections without allocating their payloads.
        $reader.BaseStream.Position+=512
        function Skip-Bytes([long]$n){
            if($n -lt 0 -or $n -gt ($reader.BaseStream.Length-$reader.BaseStream.Position)){throw 'Truncated HPL9 packet'}
            $reader.BaseStream.Position+=$n
        }
        function Skip-Words {
            $n=[Net.IPAddress]::NetworkToHostOrder($reader.ReadInt32())
            if($n -lt 0 -or $n -gt 16777216){throw 'Invalid HPL9 word count'}
            Skip-Bytes (4L*$n)
        }
        $hashes=@()
        for($packet=0;$packet -lt 7;$packet++){
            # One lane answers in order. The number is not part of the packet.
            if([Net.IPAddress]::NetworkToHostOrder($reader.ReadInt32()) -ne $packet){throw 'Unexpected reply number'}
            $begin=$reader.BaseStream.Position
            $n=[Net.IPAddress]::NetworkToHostOrder($reader.ReadInt32())
            if($n -lt 0 -or $n -gt 4194304){throw 'Invalid chunk length'}
            Skip-Bytes ($n+1025L)
            Skip-Words;Skip-Words;Skip-Bytes 4;Skip-Words;Skip-Words
            $deep=$reader.ReadByte()
            if($deep -eq 1){Skip-Words;Skip-Words}elseif($deep -ne 0){throw 'Invalid deep flag'}
            Skip-Words
            $end=$reader.BaseStream.Position
            if($packet -in 0,2){
                $reader.BaseStream.Position=$begin
                $sha=[Security.Cryptography.SHA256]::Create()
                try{
                    $remaining=$end-$begin
                    while($remaining -gt 0){
                        $buf=$reader.ReadBytes([int][Math]::Min(65536L,$remaining))
                        if(!$buf.Length){throw 'Truncated packet during hashing'}
                        [void]$sha.TransformBlock($buf,0,$buf.Length,$buf,0)
                        $remaining-=$buf.Length
                    }
                    [void]$sha.TransformFinalBlock([byte[]]@(),0,0)
                    $hashes+=([BitConverter]::ToString($sha.Hash))
                }finally{$sha.Dispose()}
            }
        }
        if($reader.BaseStream.Position -ne $reader.BaseStream.Length){throw 'Trailing HPL9 bytes'}
        if($hashes.Count -ne 2 -or $hashes[0] -ne $hashes[1]){throw "$name cached edit restoration differs from original packet"}
        Write-Host "PASS $name complete snapshot restoration"

    }finally{$reader.Dispose()}
    $hash=(Get-FileHash $path).Hash
    Write-Host "$name $((Get-Item $path).Length) bytes $hash"
    return $hash
}
$java=Measure-Worker 'java' "out;$Bridge;out-test;lib/*" $true
$check=Measure-Worker 'verify' "$Bridge;out;out-test;lib/*" $true
$rust=Measure-Worker 'production' "$Bridge;out;out-test;lib/*" $false
if($java -ne $check -or $java -ne $rust){throw 'HPL9 output differs'}
if($CheckColumnGround){
    $column=Measure-Worker 'column-ground' "$Bridge;out;out-test;lib/*" $false $true
    if($java -ne $column){throw 'Compact per-column ground output differs from original and batch'}
    Write-Host 'PASS compact per-column ground fallback matches batch and original'
}
if($CheckScalarColumns){
    if(!$NativeBase){throw 'Scalar climate comparison requires -NativeBase'}
    $scalar=Measure-Worker 'scalar-columns' "$Bridge;out;out-test;lib/*" $false $false $true
    if($java -ne $scalar){throw 'Scalar climate output differs from original and batch'}
    Write-Host 'PASS scalar climate fallback matches batch and original'
}
if($CheckScalarDrainage){
    if(!$NativeBase){throw 'Scalar drainage comparison requires -NativeBase'}
    $scalar=Measure-Worker 'scalar-drainage' "$Bridge;out;out-test;lib/*" $false $false $false $true
    if($java -ne $scalar){throw 'Scalar drainage output differs from original and batch'}
    Write-Host 'PASS original drainage search fallback matches native and original'
}
if($CheckScalarRiverFinish){
    $scalar=Measure-Worker 'scalar-river-finish' "$Bridge;out;out-test;lib/*" $false $false $false $false $true
    if($java -ne $scalar){throw 'Original river path/finalization output differs from optimized and original'}
    Write-Host 'PASS original river path/finalization fallback matches optimized and original'
}
Write-Host "PASS generation=$Generation seed=$Seed cubic=$($Cubic.IsPresent) nativeBase=$($NativeBase.IsPresent)"

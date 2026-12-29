# Windows PowerShell 5.1 or PowerShell 7. Compare the complete HPL8 stream including edits and mesh order.
param([int]$Seed=5,[switch]$Cubic,[switch]$NativeBase,[string]$Bridge='native/target/bridge')
$ErrorActionPreference='Stop'
$root=(Resolve-Path "$PSScriptRoot/../..").Path
$dir=Join-Path $root 'native/target/worker-check'
New-Item -ItemType Directory -Force -Path $dir | Out-Null
function Write-Number($pipe,[int]$value){
    $pipe.Write([Net.IPAddress]::HostToNetworkOrder($value))
}
function Measure-Worker([string]$name,[string]$cp,[bool]$verify){
    $info=[Diagnostics.ProcessStartInfo]::new('java')
    $info.WorkingDirectory=$root
    $info.UseShellExecute=$false
    $info.CreateNoWindow=$true
    $info.RedirectStandardInput=$true
    $info.RedirectStandardOutput=$true
    $arguments=@('-Xmx2g','--enable-native-access=ALL-UNNAMED',"-Dhp.verify=$($verify.ToString().ToLowerInvariant())","-Dcubic=$($Cubic.IsPresent.ToString().ToLowerInvariant())","-Dhp.nativeLand=$($NativeBase.IsPresent.ToString().ToLowerInvariant())",'-Dhp.made=test-home/made','-cp',$cp,'hp.Live',"$Seed",'false')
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
        # Original, modified center plus neighbour halo, remesh, negative coordinates.
        foreach($request in @(@(65,58,0),@(65,58,1),@(66,58,0),@(-4,-5,0),@(150,-122,0),@(-310,262,0))){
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
    # negotiated mode in HPL8 independently of command-line formatting.
    $reader=[IO.BinaryReader]::new([IO.File]::OpenRead($path))
    try{
        if([Text.Encoding]::ASCII.GetString($reader.ReadBytes(4)) -ne 'HPL8'){throw 'Unexpected protocol'}
        $reader.BaseStream.Position=12+256
        $groups=[Net.IPAddress]::NetworkToHostOrder($reader.ReadInt32())
        for($g=0;$g -lt $groups;$g++){
            $length=[Net.IPAddress]::NetworkToHostOrder($reader.ReadInt16())
            $reader.BaseStream.Position+=24*$length
        }
        $reader.BaseStream.Position+=65536*2
        if($reader.ReadBoolean() -ne $Cubic.IsPresent){throw 'Unexpected terrain mode'}
    }finally{$reader.Dispose()}
    $hash=(Get-FileHash $path).Hash
    Write-Host "$name $((Get-Item $path).Length) bytes $hash"
    return $hash
}
$java=Measure-Worker 'java' "out;$Bridge;out-test;lib/*" $true
$check=Measure-Worker 'verify' "$Bridge;out;out-test;lib/*" $true
$rust=Measure-Worker 'production' "$Bridge;out;out-test;lib/*" $false
if($java -ne $check -or $java -ne $rust){throw 'HPL8 output differs'}
Write-Host "PASS seed=$Seed cubic=$($Cubic.IsPresent) nativeBase=$($NativeBase.IsPresent)"

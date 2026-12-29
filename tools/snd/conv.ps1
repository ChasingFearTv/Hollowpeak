param([string]$List, [string]$Out)
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$null = [Windows.Media.Transcoding.MediaTranscoder, Windows.Media, ContentType = WindowsRuntime]
$null = [Windows.Media.MediaProperties.MediaEncodingProfile, Windows.Media, ContentType = WindowsRuntime]
$null = [Windows.Storage.StorageFile, Windows.Storage, ContentType = WindowsRuntime]
$m = [System.WindowsRuntimeSystemExtensions].GetMethods()
$op = ($m | Where-Object { $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' })[0]
$ap = ($m | Where-Object { $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncActionWithProgress`1' })[0]
function Wait-Op($o, $t) { $k = $op.MakeGenericMethod($t).Invoke($null, @($o)); $k.Wait(); $k.Result }
$folder = Wait-Op ([Windows.Storage.StorageFolder]::GetFolderFromPathAsync($Out)) ([Windows.Storage.StorageFolder])
$n = 0; $bad = 0
foreach ($line in [IO.File]::ReadAllLines($List)) {
  $p = $line.Split('|'); if (Test-Path -LiteralPath (Join-Path $Out $p[1])) { $n++; continue }
  try {
    $f = Wait-Op ([Windows.Storage.StorageFile]::GetFileFromPathAsync($p[0])) ([Windows.Storage.StorageFile])
    $o = Wait-Op ($folder.CreateFileAsync($p[1], [Windows.Storage.CreationCollisionOption]::ReplaceExisting)) ([Windows.Storage.StorageFile])
    $prof = [Windows.Media.MediaProperties.MediaEncodingProfile]::CreateWav([Windows.Media.MediaProperties.AudioEncodingQuality]::High)
    $prof.Audio = [Windows.Media.MediaProperties.AudioEncodingProperties]::CreatePcm(44100, 2, 16)
    $t = New-Object Windows.Media.Transcoding.MediaTranscoder
    $r = Wait-Op ($t.PrepareFileTranscodeAsync($f, $o, $prof)) ([Windows.Media.Transcoding.PrepareTranscodeResult])
    if ($r.CanTranscode) { $k = $ap.MakeGenericMethod([double]).Invoke($null, @($r.TranscodeAsync())); $k.Wait(); $n++ } else { $bad++; Write-Output "cannot: $($p[0]) $($r.FailureReason)" }
  } catch { $bad++; Write-Output "failed: $($p[0]) $($_.Exception.Message)" }
}
Write-Output "$n converted, $bad failed"

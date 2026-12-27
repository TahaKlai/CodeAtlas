param([ValidateRange(1024,65535)][int]$Port=50900,[switch]$NoBrowser,[switch]$Rebuild)
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot
Push-Location $root
try {
$url="http://127.0.0.1:$Port"
$bundled=Test-Path (Join-Path $root 'bin\codeatlas.exe')
if ($bundled -and $Rebuild){throw 'Rebuilding requires the source checkout.'}
if ($bundled){New-Item -ItemType Directory -Force -Path (Join-Path $root 'target') | Out-Null}
$exe=if ($bundled){Join-Path $root 'bin\codeatlas.exe'}else{Join-Path $root 'target\debug\codeatlas.exe'}
function Get-AtlasHealth {
    try { Invoke-RestMethod "$url/api/health" -TimeoutSec 2 } catch { return $null }
}
$health=Get-AtlasHealth
if ($health) {
    if ($health.name -ne 'CodeAtlas' -or (Get-Process -Id $health.pid).Path -ne $exe) { throw 'Port in use by another application.' }
    if ($Rebuild) { throw 'Run stop.ps1 before rebuilding.' }
} else {
    if ($Rebuild -or !(Test-Path $exe)) {
        Get-Command cargo -ErrorAction Stop | Out-Null
        cargo build --locked
        if ($LASTEXITCODE) {throw 'Rust build failed'}
    }
    if ($Rebuild -or !(Test-Path frontend/dist/index.html)) {
        if ($bundled){throw 'Missing frontend files. Extract the complete archive.'}
        Get-Command node,npm.cmd -ErrorAction Stop | Out-Null
        npm.cmd --prefix frontend ci --no-audit --no-fund
        if ($LASTEXITCODE) {throw 'Frontend install failed'}
        npm.cmd --prefix frontend run build
        if ($LASTEXITCODE) {throw 'Frontend build failed'}
    }
    $process=Start-Process -FilePath $exe -WorkingDirectory $root -ArgumentList "serve examples/Orbit --port $Port" -WindowStyle Hidden -PassThru
    for ($i=0;$i -lt 30;$i++){
        Start-Sleep -Milliseconds 250
        if ($process.HasExited){throw "Could not start CodeAtlas on $Port"}
        $health=Get-AtlasHealth
        if ($health.name -eq 'CodeAtlas' -and $health.pid -eq $process.Id){break}
    }
    if (!$health -or $health.pid -ne $process.Id){throw 'Server did not become ready'}
    "$($process.Id) $($process.StartTime.ToUniversalTime().Ticks)" | Set-Content "target/atlas-$Port.pid"
}
if ((Invoke-WebRequest $url -UseBasicParsing).Content -notmatch 'CodeAtlas'){throw 'Frontend unavailable'}
Write-Host "CodeAtlas ready at $url"
if (!$NoBrowser){Start-Process $url}
} finally {Pop-Location}

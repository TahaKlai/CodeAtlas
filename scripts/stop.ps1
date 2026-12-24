param([ValidateRange(1024,65535)][int]$Port=50900)
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot
$file=Join-Path $root "target\atlas-$Port.pid"
if (!(Test-Path $file)){Write-Host 'No local instance recorded';return}
$record=(Get-Content $file -First 1).Split(' ')
$proc=Get-Process -Id ([int]$record[0]) -ErrorAction SilentlyContinue
if (!$proc){return}
if ($proc.Path -ne (Join-Path $root 'target\debug\codeatlas.exe') -or $proc.StartTime.ToUniversalTime().Ticks -ne [long]$record[1]){throw 'Instance mismatch'}
$health=Invoke-RestMethod "http://127.0.0.1:$Port/api/health" -TimeoutSec 3
if ($health.name -ne 'CodeAtlas' -or $health.pid -ne $proc.Id){throw 'Health mismatch'}
$proc.Kill()
$proc.WaitForExit()
Remove-Item -LiteralPath $file
Write-Host 'CodeAtlas stopped'

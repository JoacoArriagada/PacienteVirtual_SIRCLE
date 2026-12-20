$ErrorActionPreference = 'Stop'
$repo = (& git -C $PSScriptRoot rev-parse --show-toplevel).Trim()
$evidence = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$compose = Join-Path $evidence 'compose-t093.yaml'
$sourceImage = 'sircle-m02-t093-c68fa-src:local'
$backendImage = 'sircle-m02-t093-c68fa:local'
$frontendImage = 'sircle-m02-t093-c68fa-frontend:local'
$seedContainer = 'm02-t093-c68fa-seed-r3'
$dbVolume = 'm02-t093-c68fa-db-r3'
$seed = Join-Path $evidence 'pruebas\directed-recheck-c68fa\pruebas\seed-T062.sqlite'
$db = Join-Path $evidence 'pruebas\browser-test-c68fa-r5.sqlite'
$nav = Join-Path $evidence 'pruebas\navegador-compose-r5'
$logs = Join-Path $evidence 'pruebas\compose-r5'
if (-not (Test-Path -LiteralPath $seed -PathType Leaf)) { throw "Missing fresh candidate T062 seed: $seed" }
if (Test-Path -LiteralPath $db) { throw "Refusing to overwrite DB: $db" }
if (Test-Path -LiteralPath $nav) { throw "Refusing to overwrite browser output: $nav" }
if (Get-NetTCPConnection -LocalPort 8080 -State Listen -ErrorAction SilentlyContinue) { throw 'Loopback port 8080 is already in use.' }
New-Item -ItemType Directory -Path $logs,$nav -Force | Out-Null
$env:M02_T093_DB_VOLUME = $dbVolume
$env:SIRCLE_CHROMIUM = 'C:\Program Files\Google\Chrome\Application\chrome.exe'
$env:M02_CANDIDATE_SHA = 'c68fa1768dcefddbd309e5c18034e1e06c346670'
$docker = (Get-Command docker.exe).Source
$composeArgs = @('compose','--project-name','m02-t093-c68fa-r5','--file',$compose)
$seedCreated = $false
$dbVolumeCreated = $false
$composeAttempted = $false

function Invoke-Logged([string]$label,[string[]]$arguments) {
  $previous = $ErrorActionPreference
  try {
    $ErrorActionPreference = 'Continue'
    $output = & $docker @arguments 2>&1
    $code = $LASTEXITCODE
  } finally {
    $ErrorActionPreference = $previous
  }
  $record = @("exit_code=$code",'--- stdout/stderr ---') + @($output | ForEach-Object { $_.ToString() })
  Set-Content -LiteralPath (Join-Path $logs ($label + '.log')) -Value $record -Encoding utf8
  return [int]$code
}

try {
  $images = Invoke-Logged 'image-identities' @('image','inspect',$backendImage,$frontendImage,'--format','{{.RepoTags}} {{.Id}} {{json .RepoDigests}}')
  if ($images -ne 0) { throw "Candidate image inspect exited $images" }
  Copy-Item -LiteralPath $seed -Destination $db
  $seedHash = (Get-FileHash -Algorithm SHA256 -LiteralPath $seed).Hash.ToLowerInvariant()
  $dbHash = (Get-FileHash -Algorithm SHA256 -LiteralPath $db).Hash.ToLowerInvariant()
  Set-Content -LiteralPath (Join-Path $logs 'seed-manifest.txt') -Value @("source=$seed","source_sha256=$seedHash","isolated_db=$db","isolated_db_sha256=$dbHash") -Encoding utf8

  $volume = Invoke-Logged 'db-volume-create' @('volume','create',$dbVolume)
  if ($volume -ne 0) { throw "DB volume create exited $volume" }
  $dbVolumeCreated = $true
  $create = Invoke-Logged 'db-seeder-create' @('create','--name',$seedContainer,'--network','none','--mount',"type=volume,source=$dbVolume,target=/seed",'--entrypoint','bash',$sourceImage,'-c','sleep 300')
  if ($create -ne 0) { throw "DB seeder create exited $create" }
  $seedCreated = $true
  $copy = Invoke-Logged 'db-seed-copy' @('cp',$db,"${seedContainer}:/seed/browser-test.sqlite")
  if ($copy -ne 0) { throw "DB seed copy exited $copy" }
  $start = Invoke-Logged 'db-seeder-start' @('start',$seedContainer)
  if ($start -ne 0) { throw "DB seeder start exited $start" }
  $verify = Invoke-Logged 'db-volume-verify' @('exec',$seedContainer,'sha256sum','/seed/browser-test.sqlite')
  if ($verify -ne 0) { throw "DB volume verify exited $verify" }
  [void](Invoke-Logged 'db-seeder-remove' @('rm','--force',$seedContainer))
  $seedCreated = $false

  $composeAttempted = $true
  $up = Invoke-Logged 'compose-up' ($composeArgs + @('up','-d','--wait','--wait-timeout','90'))
  if ($up -ne 0) { throw "Compose up exited $up" }
  $status = Invoke-Logged 'compose-ps' ($composeArgs + @('ps','--format','json'))
  if ($status -ne 0) { throw "Compose ps exited $status" }

  Push-Location (Join-Path $repo 'frontend')
  try {
    $previous = $ErrorActionPreference
    try {
      $ErrorActionPreference = 'Continue'
      $browserOutput = & node.exe scripts/verificar-revision-docente.mjs $nav 2>&1
      $browserCode = $LASTEXITCODE
    } finally {
      $ErrorActionPreference = $previous
    }
    $record = @("exit_code=$browserCode",'--- stdout/stderr ---') + @($browserOutput | ForEach-Object { $_.ToString() })
    Set-Content -LiteralPath (Join-Path $logs 'playwright.log') -Value $record -Encoding utf8
  } finally {
    Pop-Location
  }
  if ($browserCode -ne 0) { throw "Playwright exited $browserCode; inspect compose-r5/playwright.log" }
} finally {
  if ($composeAttempted) {
    [void](Invoke-Logged 'compose-logs' ($composeArgs + @('logs','--no-color')))
    [void](Invoke-Logged 'frontend-nginx-logs' ($composeArgs + @('logs','--no-color','frontend')))
    [void](Invoke-Logged 'compose-down' ($composeArgs + @('down')))
    [void](Invoke-Logged 'compose-remaining' @('ps','-a','--filter','name=m02-t093-c68fa-r5','--format','{{.ID}} {{.Names}} {{.Status}}'))
  }
  if ($seedCreated) { [void](Invoke-Logged 'db-seeder-remove' @('rm','--force',$seedContainer)) }
  if ($dbVolumeCreated) { [void](Invoke-Logged 'db-volume-remove' @('volume','rm',$dbVolume)) }
}

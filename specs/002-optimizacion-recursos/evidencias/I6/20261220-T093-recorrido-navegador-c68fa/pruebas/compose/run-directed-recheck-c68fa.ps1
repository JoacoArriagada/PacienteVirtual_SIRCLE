$ErrorActionPreference = 'Stop'
$docker = (Get-Command docker.exe).Source
$repo = (& git -C $PSScriptRoot rev-parse --show-toplevel).Trim()
$evidence = Split-Path -Parent $PSScriptRoot
$script = Join-Path $PSScriptRoot 'run-directed-recheck-c68fa.sh'
$outRelative = 'specs/002-optimizacion-recursos/evidencias/I6/20261220-recheck-T090-T103-c68fa'
$output = Join-Path $evidence 'directed-recheck-c68fa'
$container = 'm02-b-c68fa-directed-recheck-r1'
$targetVolume = 'm02-b-c68fa-directed-target-r1'
$runnerLog = Join-Path $PSScriptRoot 'directed-recheck-runner-r1.log'
if (-not (Test-Path -LiteralPath $script -PathType Leaf)) { throw "Missing adapted directed script: $script" }
if (Test-Path -LiteralPath $output) { throw "Refusing to overwrite output: $output" }
New-Item -ItemType Directory -Path $output | Out-Null

function Invoke-Logged([string]$name,[string[]]$dockerArgs) {
  $previous = $ErrorActionPreference
  try {
    $ErrorActionPreference = 'Continue'
    $result = & $docker @dockerArgs 2>&1
    $code = $LASTEXITCODE
  } finally {
    $ErrorActionPreference = $previous
  }
  $records = @("exit_code=$code",'--- stdout/stderr ---') + @($result | ForEach-Object { $_.ToString() })
  Set-Content -LiteralPath (Join-Path $PSScriptRoot ($name + '.log')) -Value $records -Encoding utf8
  return [int]$code
}

$volumeCreated = $false
$containerCreated = $false
$runCode = $null
try {
  $volume = Invoke-Logged 'directed-target-volume-create' @('volume','create',$targetVolume)
  if ($volume -ne 0) { throw "Target volume creation failed: $volume" }
  $volumeCreated = $true
  $create = Invoke-Logged 'directed-container-create' @('create','--name',$container,'--network','none','--mount','type=volume,source=sircle-m02-cargo-registry,target=/cargo-registry,readonly','--mount',"type=volume,source=$targetVolume,target=/target",'--env','CARGO_HOME=/tmp/cargo-home','--workdir','/workspace','--entrypoint','bash','sircle-m02-t093-c68fa:local','/tmp/run-directed-recheck-c68fa.sh')
  if ($create -ne 0) { throw "Directed container create failed: $create" }
  $containerCreated = $true
  $copy = Invoke-Logged 'directed-script-copy' @('cp',$script,"${container}:/tmp/run-directed-recheck-c68fa.sh")
  if ($copy -ne 0) { throw "Directed script copy failed: $copy" }
  $start = Invoke-Logged 'directed-container-start' @('start',$container)
  if ($start -ne 0) { throw "Directed container start failed: $start" }
  $state = ''
  for ($i = 0; $i -lt 600; $i++) {
    $stateOutput = & $docker inspect --format '{{.State.Status}} {{.State.ExitCode}}' $container 2>&1
    if ($LASTEXITCODE -ne 0) { throw "Directed inspect failed: $($stateOutput -join ' ')" }
    $state = ($stateOutput -join '').Trim()
    if ($state.StartsWith('exited ') -or $state.StartsWith('dead ')) { break }
    if (($i % 30) -eq 0) { Add-Content -LiteralPath $runnerLog -Value "still_running_seconds=$i" -Encoding utf8 }
    Start-Sleep -Seconds 1
  }
  $previous = $ErrorActionPreference
  try {
    $ErrorActionPreference = 'Continue'
    $containerLogs = & $docker logs $container 2>&1
    $logsCode = $LASTEXITCODE
  } finally {
    $ErrorActionPreference = $previous
  }
  $logText = @("container_state=$state", "docker_logs_exit=$logsCode", '--- stdout/stderr ---') + @($containerLogs | ForEach-Object { $_.ToString() })
  Set-Content -LiteralPath $runnerLog -Value $logText -Encoding utf8
  if (-not $state.StartsWith('exited 0')) { throw "Directed recheck failed or timed out: $state; inspect $runnerLog" }
  $copyOut = Invoke-Logged 'directed-output-copy' @('cp',"${container}:/workspace/$outRelative/.",$output)
  if ($copyOut -ne 0) { throw "Directed output copy failed: $copyOut" }
  $runCode = 0
} finally {
  if ($containerCreated) { [void](Invoke-Logged 'directed-container-remove' @('rm','--force',$container)) }
  if ($volumeCreated) {
    if ($runCode -eq 0) { [void](Invoke-Logged 'directed-target-volume-remove' @('volume','rm',$targetVolume)) }
    else { Set-Content -LiteralPath (Join-Path $PSScriptRoot 'directed-target-volume-retained.txt') -Value $targetVolume -Encoding ascii }
  }
}

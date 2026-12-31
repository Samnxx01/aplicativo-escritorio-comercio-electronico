# Prueba los permisos de escritura y eliminación con un archivo compartido y otro bloqueado.
# El código 2 indica que NSIS canceló la operación en modo silencioso.
$ErrorActionPreference = 'Stop'
$bin = Join-Path $PSScriptRoot '../target/installer'
$fixture = Join-Path $bin 'fixture-only'
$sample = Join-Path $fixture 'software-escritorio.exe'
[void][IO.Directory]::CreateDirectory($fixture)
if (!(Test-Path -LiteralPath $sample)) {
    [IO.File]::WriteAllText($sample, 'fixture only')
}
if ([IO.File]::ReadAllText($sample) -ne 'fixture only') { throw 'Unexpected test file' }
& "$env:LOCALAPPDATA\tauri\NSIS-3.13\makensis.exe" /V2 (Join-Path $PSScriptRoot 'test-hooks.nsi')
if ($LASTEXITCODE) { throw 'NSIS compilation failed' }

function Test-DesktopHook([string] $Name, [int] $Expected) {
    $options = @{FilePath=(Join-Path $bin $Name); WindowStyle='Hidden'; Wait=$true; PassThru=$true}
    if ($Name -eq 'test-hooks-un.exe') { $options.ArgumentList = "_?=$((Resolve-Path $bin).Path)" }
    $process = Start-Process @options
    if ($process.ExitCode -ne $Expected) { throw "$Name returned $($process.ExitCode), expected $Expected" }
    Write-Output "$Name OK (exit $Expected)"
}
$shared = [IO.File]::Open($sample,'Open','Read',([IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete))
try {
    Test-DesktopHook 'test-hooks.exe' 0
    Test-DesktopHook 'test-hooks-un.exe' 0
} finally { $shared.Dispose() }
$locked = [IO.File]::Open($sample,'Open','Read','Read')
try {
    Test-DesktopHook 'test-hooks.exe' 2
    Test-DesktopHook 'test-hooks-un.exe' 2
} finally { $locked.Dispose() }

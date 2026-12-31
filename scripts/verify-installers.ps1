# Verifica nombres y cabeceras de los dos paquetes de la versión configurada y escribe sus sumas SHA-256.
﻿param(
    [string] $BundleDirectory = (Join-Path $PSScriptRoot '../src-tauri/target/release/bundle')
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path -LiteralPath $BundleDirectory).Path
$config = Get-Content -Raw -Encoding UTF8 (Join-Path $PSScriptRoot '../src-tauri/tauri.conf.json') | ConvertFrom-Json
$checksums = foreach ($target in @('nsis','msi')) {
    $extension = if ($target -eq 'msi') { 'msi' } else { 'exe' }
    $files = @(Get-ChildItem -LiteralPath (Join-Path $root $target) -File -Filter "*.$extension" |
        Where-Object { $_.Name.StartsWith("$($config.productName)_$($config.version)_") })
    if ($files.Count -ne 1) { throw "Se esperaba un instalador $target de la versión $($config.version)." }
    $file = $files[0]
    $reader = [IO.File]::OpenRead($file.FullName)
    try {
        $header = New-Object byte[] 8
        if ($reader.Read($header,0,8) -ne 8) { throw "Archivo truncado: $file" }
        $signature = [BitConverter]::ToString($header)
        if ($target -eq 'nsis' -and !$signature.StartsWith('4D-5A')) { throw "Cabecera EXE inválida" }
        if ($target -eq 'msi' -and $signature -ne 'D0-CF-11-E0-A1-B1-1A-E1') { throw "Cabecera MSI inválida" }
    } finally { $reader.Dispose() }
    $hash = (Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  $target/$($file.Name)"
}
$checksums | Set-Content -Encoding ascii -LiteralPath (Join-Path $root 'SHA256SUMS.txt')
$checksums

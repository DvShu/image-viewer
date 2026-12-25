param(
    [string]$BinaryPath = 'target/x86_64-pc-windows-msvc/release/image-viewer.exe',

    [Parameter(Mandatory)]
    [string]$OutputPath
)

$ErrorActionPreference = 'Stop'

$binary = Get-Item -LiteralPath $BinaryPath
if ($binary.PSIsContainer -or $binary.Name -ine 'image-viewer.exe') {
    throw "Expected image-viewer.exe, got '$BinaryPath'."
}

$archive = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputPath)
if ([IO.Path]::GetExtension($archive) -ine '.zip') {
    throw "Output path must end in .zip: '$OutputPath'."
}

[IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($archive)) | Out-Null
$root = Split-Path -Parent $PSScriptRoot
$files = @(
    $binary.FullName
    (Join-Path $root 'LICENSE')
    (Join-Path $root 'THIRD_PARTY_NOTICES.md')
    (Join-Path $root 'licenses')
)
Compress-Archive -LiteralPath $files -DestinationPath $archive

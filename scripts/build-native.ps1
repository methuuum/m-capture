$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$packages = Join-Path $root 'native\packages'
$out = Join-Path $root 'src-tauri\native-bin'
$source = (Resolve-Path -LiteralPath (Join-Path $root 'native\Recorder.cs')).Path
New-Item -ItemType Directory -Force $out | Out-Null
nuget install ScreenRecorderLib -Version 6.6.0 -OutputDirectory $packages -NonInteractive -Source https://api.nuget.org/v3/index.json
if ($LASTEXITCODE -ne 0) { throw 'NuGet restore failed' }
$pkg = Join-Path $packages 'ScreenRecorderLib.6.6.0'
$dll = (Resolve-Path -LiteralPath (Join-Path $pkg 'build\x64\ScreenRecorderLib.dll')).Path
Copy-Item -LiteralPath $dll -Destination $out -Force
Copy-Item -LiteralPath (Join-Path $pkg 'LICENSE') -Destination (Join-Path $out 'ScreenRecorderLib-LICENSE.txt') -Force
$csc = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
$exe = Join-Path $out 'M-Capture-Recorder.exe'
Write-Host "Compiling native recorder: $source"
Push-Location -LiteralPath $root
try {
    $compilerArgs = @('/nologo', '/target:exe', '/platform:x64', '/optimize+', '/reference:System.Core.dll', '/reference:System.Windows.Forms.dll', '/reference:System.Drawing.dll', '/reference:System.Web.Extensions.dll', "/reference:$dll", "/out:$exe", $source)
    & $csc @compilerArgs
    if ($LASTEXITCODE -ne 0) { throw 'Native recorder compilation failed' }
    if (!(Test-Path -LiteralPath $exe -PathType Leaf)) { throw 'Native recorder executable missing after compilation' }
} finally {
    Pop-Location
}

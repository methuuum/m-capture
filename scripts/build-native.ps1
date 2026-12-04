$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$packages = Join-Path $root 'native/packages'
$out = Join-Path $root 'src-tauri/native-bin'
New-Item -ItemType Directory -Force $out | Out-Null
nuget install ScreenRecorderLib -Version 6.6.0 -OutputDirectory $packages -NonInteractive -Source https://api.nuget.org/v3/index.json
if ($LASTEXITCODE -ne 0) { throw 'NuGet restore failed' }
$pkg = Join-Path $packages 'ScreenRecorderLib.6.6.0'
$dll = Join-Path $pkg 'build/x64/ScreenRecorderLib.dll'
if (!(Test-Path $dll)) { throw 'x64 recorder DLL missing' }
Copy-Item $dll $out -Force
Copy-Item (Join-Path $pkg 'LICENSE') (Join-Path $out 'ScreenRecorderLib-LICENSE.txt') -Force
$csc = Join-Path $env:WINDIR 'Microsoft.NET/Framework64/v4.0.30319/csc.exe'
& $csc /nologo /target:exe /platform:x64 /optimize+ /reference:System.Core.dll /reference:System.Windows.Forms.dll /reference:System.Drawing.dll /reference:System.Web.Extensions.dll "/reference:$dll" "/out:$out/M-Capture-Recorder.exe" "$root/native/Recorder.cs"
if ($LASTEXITCODE -ne 0) { throw 'Native recorder compilation failed' }

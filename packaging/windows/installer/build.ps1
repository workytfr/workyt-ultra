param(
    [Parameter(Mandatory)][string]$Stage,
    [Parameter(Mandatory)][string]$Version,
    [string]$QaTag = ''
)
$ErrorActionPreference = 'Stop'
$framework = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319'
$root = (Resolve-Path "$PSScriptRoot\..\..\..").Path
$assets = Join-Path $Stage 'art'
& cargo run --quiet --locked --example installer_assets --manifest-path "$root\Cargo.toml" -- $assets
if ($LASTEXITCODE -ne 0) { throw 'Échec du rendu des illustrations.' }
$resources = Join-Path $Stage 'WorkytSetup.g.resources'
$writer = New-Object System.Resources.ResourceWriter($resources)
try {
    foreach ($file in Get-ChildItem -LiteralPath $assets -Filter '*.png') {
        $writer.AddResource($file.Name, [IO.File]::OpenRead($file.FullName), $true)
    }
    foreach ($font in 'FunnelDisplay-Regular','FunnelDisplay-Bold','Montserrat-Regular','Montserrat-SemiBold','Montserrat-Bold') {
        $writer.AddResource("fonts/$($font.ToLowerInvariant()).ttf", [IO.File]::OpenRead("$root\assets\fonts\$font.ttf"), $true)
    }
} finally {
    $writer.Dispose()
}
if ($Version -notmatch '^\d+\.\d+\.\d+$' -or ($QaTag -and $QaTag -notmatch '^[0-9a-f]{10}$')) { throw 'Version ou identifiant de test invalide.' }
$name = if ($QaTag) { "Workyt Ultra QA $QaTag" } else { 'Workyt Ultra' }
@"
using System.Reflection;
[assembly: AssemblyTitle("Installation de Workyt Ultra")]
[assembly: AssemblyProduct("$name")]
[assembly: AssemblyCompany("Workyt")]
[assembly: AssemblyVersion("$Version.0")]
internal static class Product { public const string Name = "$name"; public const string Version = "$Version"; }
"@ | Set-Content -Encoding utf8 -LiteralPath "$Stage\Product.cs"
$flags = @('/nologo','/target:winexe','/langversion:5','/optimize+','/codepage:65001',
    "/out:$Stage\WorkytSetup.exe", "/win32manifest:$PSScriptRoot\app.manifest", "/win32icon:$root\assets\brand\workyt-ultra.ico",
    "/resource:$resources,WorkytSetup.g.resources", "/resource:$PSScriptRoot\Window.xaml,Window.xaml",
    "/reference:$framework\WPF\WindowsBase.dll", "/reference:$framework\WPF\PresentationCore.dll",
    "/reference:$framework\WPF\PresentationFramework.dll", "/reference:$framework\System.Xaml.dll")
if ($QaTag) { $flags += '/define:QA' }
& "$framework\csc.exe" @flags "$Stage\Product.cs" "$PSScriptRoot\Setup.cs"
if ($LASTEXITCODE -ne 0) { throw 'Échec de compilation de la fenêtre Windows.' }

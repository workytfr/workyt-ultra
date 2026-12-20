# Construit uniquement le MSIX à partir de la version portable déjà testée.
[CmdletBinding()]
param([string]$IdentityName, [string]$Version)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path "$PSScriptRoot\..\..").Path
$dist = "$root\target\distribution"
if (!$Version) { $Version = (Get-Item "$root\target\release\workyt-ultra.exe").VersionInfo.ProductVersion }
if ($Version -notmatch '^\d+\.\d+\.\d+$') { throw 'Version incorrecte.' }
$base = "Workyt-Ultra-$Version-x64"
$portable = "$dist\$base-Portable.zip"
$setup = "$dist\$base-Setup.exe"
$hashes = Get-Content -LiteralPath "$dist\SHA256SUMS.txt"
foreach ($file in $portable,$setup) {
    $line = '{0}  {1}' -f (Get-FileHash -LiteralPath $file).Hash.ToLowerInvariant(), (Split-Path -Leaf $file)
    if ($line -notin $hashes) { throw "Empreinte modifiée pour $file." }
}
$sdk = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\makeappx.exe" |
    Sort-Object { [version]$_.Directory.Parent.Name } -Descending | Select-Object -First 1
if (!$sdk) { throw 'SDK Windows x64 requis.' }
$stage = New-Item -ItemType Directory -Path "$root\target\store-$([guid]::NewGuid())"
$payload = "$($stage.FullName)\app"
Expand-Archive -LiteralPath $portable -DestinationPath $payload
if ((Get-Item "$payload\workyt-ultra.exe").VersionInfo.ProductVersion -ne $Version) { throw 'Version incorrecte dans le ZIP.' }
$path = & "$PSScriptRoot\msix.ps1" -Payload $payload -Version $Version -MakeAppx $sdk.FullName -Destination $stage.FullName -IdentityName $IdentityName
Copy-Item -LiteralPath $path -Destination $dist -Force
$msix = Join-Path $dist (Split-Path -Leaf $path)
$files = @($setup,$portable,$msix)
$files | ForEach-Object {
    '{0}  {1}' -f (Get-FileHash -LiteralPath $_).Hash.ToLowerInvariant(), (Split-Path -Leaf $_)
} | Set-Content -LiteralPath "$dist\SHA256SUMS.txt" -Encoding ascii
Get-Item -LiteralPath $msix | Select-Object Name,Length

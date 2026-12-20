[CmdletBinding()]
param(
    [switch]$UseExistingBuild,
    [switch]$Qa,
    [ValidatePattern('^[0-9A-Fa-f]{40}$')][string]$Certificate,
    [string]$ArtifactAccount,
    [string]$ArtifactProfile,
    [string]$ExpectedPublisher = 'Workyt',
    [string]$MakeNsis,
    [string]$IdentityName,
    [string]$Publisher,
    [string]$PublisherDisplayName
)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\signing.ps1"
$signedBuild = $Certificate -or $ArtifactAccount -or $ArtifactProfile
if ($Qa -and $signedBuild) { throw 'Les installations QA ne doivent pas utiliser de certificat de production.' }
$root = (Resolve-Path "$PSScriptRoot\..\..").Path
$target = Join-Path $root 'target'
$tools = "$target\pack-tools"
$tag = [guid]::NewGuid().ToString('N').Substring(0,10)
$stage = "$target\package-$tag"
$payload = "$stage\app"
$dist = if ($Qa) { "$stage\test" } elseif ($signedBuild) { "$stage\signed" } else { "$target\distribution" }
New-Item -ItemType Directory -Force -Path $payload,$dist,$tools | Out-Null
function Confirm-ExitCode([string]$Step) {
    if ($LASTEXITCODE -ne 0) { throw "$Step a échoué (code $LASTEXITCODE)." }
}
Push-Location $root
try {
    if (!$UseExistingBuild) {
        & cargo build --release --locked
        Confirm-ExitCode 'Compilation'
    }
    $exe = Get-Item "$target\release\workyt-ultra.exe"
    $version = $exe.VersionInfo.ProductVersion
    if ($version -notmatch '^\d+\.\d+\.\d+$') { throw 'Version Windows manquante.' }
    $base = "Workyt-Ultra-$version-x64"
    $sdk = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\makeappx.exe" |
        Sort-Object { [version]$_.Directory.Parent.Name } -Descending | Select-Object -First 1
    if (!$sdk) { throw 'SDK Windows x64 requis.' }
    $signtool = Join-Path $sdk.DirectoryName 'signtool.exe'
    $settings = New-WorkytSigningConfig -Stage $stage -Tool $signtool -Certificate $Certificate -Account $ArtifactAccount -Profile $ArtifactProfile -ExpectedPublisher $ExpectedPublisher
    if ($signedBuild -and !$settings) { throw 'Configuration de signature absente.' }
    $runtime = Get-ChildItem 'C:\Program Files*\Microsoft Visual Studio\*\*\VC\Redist\MSVC\*\x64\Microsoft.VC*.CRT\vcruntime140.dll' |
        Sort-Object { $_.VersionInfo.FileVersionRaw } -Descending | Select-Object -First 1
    if (!$runtime) { throw 'Runtime Visual C++ x64 introuvable dans le dossier Redist de Visual Studio.' }
    $signature = Get-AuthenticodeSignature $runtime.FullName
    if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch 'O=Microsoft Corporation') {
        throw 'Signature Microsoft du runtime non valide.'
    }
    if (!$MakeNsis) {
        $MakeNsis = "$tools\nsis\makensis.exe"
        if (!(Test-Path -LiteralPath $MakeNsis)) {
            $archive = "$tools\nsis-3.13-setup.exe"
            & curl.exe -fsSL --max-time 90 --output $archive 'https://sourceforge.net/projects/nsis/files/NSIS%203/3.13/nsis-3.13-setup.exe/download'
            Confirm-ExitCode 'Téléchargement de NSIS'
            # Empreinte de NSIS.NSIS 3.13 dans microsoft/winget-pkgs.
            if ((Get-FileHash $archive).Hash -ne 'DB9A1038BBC0E53FEF24F423FD609979BD578E942F1BE1198DB186D1C42652A3') {
                throw 'Archive NSIS non reconnue.'
            }
            & "$env:ProgramFiles\7-Zip\7z.exe" x $archive "-o$tools\nsis" -y | Out-Host
            Confirm-ExitCode 'Extraction de NSIS'
        }
    }
    $MakeNsis = (Resolve-Path $MakeNsis).Path
    Copy-Item -LiteralPath $exe.FullName,$runtime.FullName -Destination $payload
    if ($settings) { Invoke-WorkytSignature $settings "$payload\workyt-ultra.exe" }
    & python "$PSScriptRoot\notices.py" "$payload\Notices.zip" "$payload\Exemples.zip"
    Confirm-ExitCode 'Notices des composants'
    $installer = "$dist\$base-Setup.exe"
    $qaTag = if ($Qa) { $tag } else { '' }
    & "$PSScriptRoot\installer\build.ps1" -Stage $stage -Version $version -QaTag $qaTag
    if ($settings) { Invoke-WorkytSignature $settings "$stage\WorkytSetup.exe" }
    $flags = @('/V2',"/DVERSION=$version","/DOUTPUT=$installer","/DPAYLOAD=$payload","/DUI_EXE=$stage\WorkytSetup.exe")
    if ($Qa) { $flags += "/DQA=$tag" }
    if ($settings) {
        $flags += @("/DSIGN_SETTINGS=$settings","/DSIGN_SCRIPT=$PSScriptRoot\sign-uninstaller.ps1","/DSIGN_PS=$env:SystemRoot\System32\WindowsPowerShell\v1.0\powershell.exe")
    }
    & $MakeNsis @flags "$PSScriptRoot\setup.nsi" | Out-Host
    Confirm-ExitCode 'Création du programme Windows'
    if ($settings) { Invoke-WorkytSignature $settings $installer }
    if ($Qa) {
        & "$PSScriptRoot\smoke.ps1" -Installer $installer -Tag $tag -Payload $payload
        return
    }
    $portable = "$dist\$base-Portable.zip"
    Compress-Archive -Path "$payload\*" -DestinationPath $portable -Force
    $store = & "$PSScriptRoot\msix.ps1" -Payload $payload -Version $version -MakeAppx $sdk.FullName -Destination $dist -IdentityName $IdentityName -Publisher $Publisher -PublisherDisplayName $PublisherDisplayName
    $files = @($installer,$portable,$store)
    $files | ForEach-Object {
        $file = Get-Item -LiteralPath $_
        '{0}  {1}' -f (Get-FileHash $file.FullName).Hash.ToLowerInvariant(), $file.Name
    } | Set-Content -Encoding ascii -LiteralPath "$dist\SHA256SUMS.txt"
    if ($settings) {
        $out = "$target\distribution\signed-$version-$tag"
        New-Item -ItemType Directory -Force -Path "$target\distribution" | Out-Null
        Move-Item -LiteralPath $dist -Destination $out
        Get-ChildItem -LiteralPath $out -File | Select-Object FullName,Length
    } else {
        Get-Item -LiteralPath $files | Select-Object FullName,Length
    }
} finally {
    Pop-Location
}

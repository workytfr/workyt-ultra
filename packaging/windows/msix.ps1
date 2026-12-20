param(
    [string]$Payload, [string]$Version, [string]$MakeAppx, [string]$Destination,
    [string]$IdentityName, [string]$Publisher, [string]$PublisherDisplayName
)
$ErrorActionPreference = 'Stop'
$identity = Import-PowerShellDataFile -LiteralPath "$PSScriptRoot\store-identity.psd1"
if (!$IdentityName) { $IdentityName = $identity.IdentityName }
if (!$Publisher) { $Publisher = $identity.Publisher }
if (!$PublisherDisplayName) { $PublisherDisplayName = $identity.PublisherDisplayName }
if (!$IdentityName -or $IdentityName -cne $identity.IdentityName -or
    !$Publisher -or $Publisher -cne $identity.Publisher -or
    !$PublisherDisplayName -or $PublisherDisplayName -cne $identity.PublisherDisplayName) {
    throw 'Identité incompatible avec la fiche Microsoft Store de Workyt Ultra. Vérifier store-identity.psd1.'
}
$output = "$Destination\Workyt-Ultra-$Version-x64-Store.msix"
$stage = Join-Path (Split-Path $Payload -Parent) 'store'
New-Item -ItemType Directory -Path "$stage\Assets" -Force | Out-Null
Copy-Item -LiteralPath $Payload -Destination "$stage\App" -Recurse
Add-Type -AssemblyName System.Drawing
$logo = [System.Drawing.Image]::FromFile((Resolve-Path "$PSScriptRoot\..\..\assets\brand\icon-512.png").Path)
try {
    foreach ($size in 44,50,150) {
        $bitmap = [System.Drawing.Bitmap]::new($size,$size)
        $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
        try {
            $graphics.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
            $graphics.DrawImage($logo,0,0,$size,$size)
            $bitmap.Save("$stage\Assets\Logo$size.png",[System.Drawing.Imaging.ImageFormat]::Png)
        } finally { $graphics.Dispose(); $bitmap.Dispose() }
    }
} finally { $logo.Dispose() }
$manifest = [xml](Get-Content -LiteralPath "$PSScriptRoot\AppxManifest.xml" -Encoding utf8 -Raw)
$manifest.Package.Identity.SetAttribute('Name', $IdentityName)
$manifest.Package.Identity.SetAttribute('Publisher', $Publisher)
$manifest.Package.Properties.PublisherDisplayName = $PublisherDisplayName
$manifest.Package.Identity.SetAttribute('Version', "$Version.0")
$manifest.Save("$stage\AppxManifest.xml")
& $MakeAppx pack /d $stage /p $output /o | Out-Host
if ($LASTEXITCODE -ne 0) { throw 'Création du MSIX impossible.' }
& $MakeAppx unpack /p $output /d "$stage-checked" /o | Out-Host
if ($LASTEXITCODE -ne 0) { throw 'Relecture du MSIX impossible.' }
$actual = [xml](Get-Content -LiteralPath "$stage-checked\AppxManifest.xml" -Encoding utf8 -Raw)
if ($actual.Package.Identity.Name -cne $IdentityName -or $actual.Package.Identity.Publisher -cne $Publisher -or
    $actual.Package.Identity.Version -cne "$Version.0" -or $actual.Package.Identity.ProcessorArchitecture -cne 'x64' -or
    $actual.Package.Properties.PublisherDisplayName -cne $PublisherDisplayName) {
    throw 'Les informations du manifeste relu ne correspondent pas au produit demandé.'
}
# Demander à Windows le nom de famille dérivé de l'éditeur du paquet relu.
if (!('Workyt.StoreIdentity' -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Text;
namespace Workyt {
    public static class StoreIdentity {
        [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
        private struct PackageId {
            public uint reserved, processorArchitecture;
            public ulong version;
            public string name, publisher, resourceId, publisherId;
        }

        [DllImport("kernel32.dll", CharSet = CharSet.Unicode, ExactSpelling = true)]
        private static extern int PackageFamilyNameFromId(ref PackageId id, ref uint length, StringBuilder family);

        public static string Family(string name, string publisher) {
            var id = new PackageId { name = name, publisher = publisher, processorArchitecture = 9 };
            uint length = 256;
            var family = new StringBuilder((int)length);
            int error = PackageFamilyNameFromId(ref id, ref length, family);
            if (error != 0) throw new System.ComponentModel.Win32Exception(error);
            return family.ToString();
        }
    }
}
'@
}
$family = [Workyt.StoreIdentity]::Family($actual.Package.Identity.Name, $actual.Package.Identity.Publisher)
if ($family -cne $identity.PackageFamilyName) {
    throw "Famille de paquet incorrecte. Windows indique $family, le Store attend $($identity.PackageFamilyName)."
}
Write-Host "Famille du paquet vérifiée par Windows : $family"
if ((Get-FileHash "$stage-checked\App\workyt-ultra.exe").Hash -ne (Get-FileHash "$Payload\workyt-ultra.exe").Hash) {
    throw 'Le fichier dans le paquet ne correspond pas à la compilation.'
}
$output

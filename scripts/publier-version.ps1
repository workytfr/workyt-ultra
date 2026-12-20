# Publie une version de Workyt Ultra sur GitHub (workytfr/workyt-ultra).
#
# 1. Augmenter `version` dans Cargo.toml (par exemple 0.1.2).
# 2. Lancer : .\scripts\publier-version.ps1 -Notes "Ce qui change dans cette version"
#
# Le script construit l'installeur, la version portable et le MSIX, puis crée la version
# GitHub `v<version>` avec l'installeur, la version portable et SHA256SUMS.txt. Les copies
# installées de Workyt Ultra la trouvent au démarrage et se mettent à jour toutes seules.
# Le MSIX n'est pas publié ici : il passe par le Centre des partenaires du Microsoft Store.

param(
    [string]$Notes = "",
    [switch]$UseExistingBuild
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$repo = 'workytfr/workyt-ultra'
$line = Select-String -LiteralPath "$root\Cargo.toml" -Pattern '^version\s*=\s*"([0-9]+\.[0-9]+\.[0-9]+)"' | Select-Object -First 1
if (-not $line) { throw 'Version introuvable dans Cargo.toml.' }
$version = $line.Matches[0].Groups[1].Value
$tag = "v$version"

# Les commandes externes écrivent sur stderr : ne pas les traiter comme des erreurs PowerShell.
$ErrorActionPreference = 'Continue'
& gh release view $tag --repo $repo 2>&1 | Out-Null
$exists = $LASTEXITCODE -eq 0
$ErrorActionPreference = 'Stop'
if ($exists) {
    throw "La version $tag existe déjà sur GitHub. Augmente la version dans Cargo.toml."
}

$package = "$root\packaging\windows\package.ps1"
$pkgArgs = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $package)
if ($UseExistingBuild) { $pkgArgs += '-UseExistingBuild' }
$ErrorActionPreference = 'Continue'
& powershell.exe @pkgArgs
$ErrorActionPreference = 'Stop'
if ($LASTEXITCODE -ne 0) { throw "La construction a échoué (code $LASTEXITCODE)." }

$dist = "$root\target\distribution"
$files = @(
    "$dist\Workyt-Ultra-$version-x64-Setup.exe",
    "$dist\Workyt-Ultra-$version-x64-Portable.zip",
    "$dist\SHA256SUMS.txt"
)
foreach ($f in $files) {
    if (-not (Test-Path -LiteralPath $f)) { throw "Fichier manquant : $f" }
}
$sums = Get-Content -LiteralPath "$dist\SHA256SUMS.txt"
if (-not ($sums -match "Workyt-Ultra-$version-x64-Setup\.exe$")) {
    throw "SHA256SUMS.txt ne correspond pas à la version $version."
}

if (-not $Notes) { $Notes = "Workyt Ultra $version." }
$ErrorActionPreference = 'Continue'
& gh release create $tag @files --repo $repo --target main --title "Workyt Ultra $version" --notes $Notes
$ErrorActionPreference = 'Stop'
if ($LASTEXITCODE -ne 0) { throw 'La création de la version GitHub a échoué.' }
Write-Host "Version $tag publiée : https://github.com/$repo/releases/tag/$tag"

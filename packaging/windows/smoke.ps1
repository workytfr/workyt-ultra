param(
    [Parameter(Mandatory)][string]$Installer,
    [Parameter(Mandatory)][ValidatePattern('^[a-f0-9]{10}$')][string]$Tag,
    [Parameter(Mandatory)][string]$Payload
)
$ErrorActionPreference = 'Stop'
$name = "Workyt Ultra QA $Tag"
$dir = "$env:LOCALAPPDATA\Programs\$name"
$arp = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\$name"
$class = "HKCU:\Software\Classes\WorkytUltra.QA.$Tag"
$assoc = "HKCU:\Software\Classes\.wkt-qa-$Tag"
$menu = Join-Path ([Environment]::GetFolderPath('Programs')) $name
$desktop = Join-Path ([Environment]::GetFolderPath('DesktopDirectory')) "$name.lnk"
$testFile = Join-Path $dir 'Fiche témoin.wkt'
if ((Test-Path $desktop) -or (Test-Path $dir) -or (Test-Path $arp) -or (Test-Path $menu) -or (Test-Path $class) -or (Test-Path $assoc)) {
    throw 'Le dossier ou les clés de test existent déjà.'
}
function Invoke-QA([string]$File,[string]$Arguments) {
    $proc = Start-Process -FilePath $File -ArgumentList $Arguments -WindowStyle Hidden -Wait -PassThru
    if ($proc.ExitCode -ne 0) { throw "$File a renvoyé le code $($proc.ExitCode)." }
}
try {
    $previous = $env:WORKYT_INSTALLER_EXERCISE
    try {
        $env:WORKYT_INSTALLER_EXERCISE = '1'
        Invoke-QA $Installer '/INTERACTIVE_QA'
    } finally { $env:WORKYT_INSTALLER_EXERCISE = $previous }
    if (!(Test-Path $desktop)) { throw 'Raccourci du Bureau manquant.' }
    if (!(Test-Path "$menu\$name.lnk") -or !(Test-Path $arp)) { throw 'Raccourci ou désinstallation manquants.' }
    $command = (Get-Item "$class\shell\open\command").GetValue('')
    if ($command -ne ('"' + $dir + '\workyt-ultra.exe" "%1"')) { throw "Commande erronée $command" }
    if ((Get-Item $assoc).GetValue('') -ne "WorkytUltra.QA.$Tag") { throw 'Extension non associée.' }
    Copy-Item -LiteralPath "$PSScriptRoot\..\..\docs\exemples\formes-workyt.wkt" -Destination $testFile
    Invoke-QA $Installer '/S'
    foreach ($file in 'workyt-ultra.exe','vcruntime140.dll','Exemples.zip','Notices.zip') {
        if ((Get-FileHash "$dir\$file").Hash -ne (Get-FileHash "$Payload\$file").Hash) { throw "Fichier altéré $file" }
    }
    $prev = $env:WORKYT_ULTRA_DEMO
    try {
        $env:WORKYT_ULTRA_DEMO = 'shape=style,wait=1.5,shot=target/windows-qa.png'
        $image = Join-Path (Get-Location).Path 'target\windows-qa.png'
        $start = Get-Date
        Invoke-QA "$dir\workyt-ultra.exe" ('"' + $testFile + '"')
        if ((Get-Item $image).LastWriteTime -lt $start) { throw 'Capture non actualisée.' }
    } finally { $env:WORKYT_ULTRA_DEMO = $prev }
} finally {
    if (Test-Path "$dir\Uninstall.exe") { Invoke-QA "$dir\Uninstall.exe" '/S' }
}
if ((Test-Path $desktop) -or (Test-Path $arp) -or (Test-Path $menu) -or (Test-Path $class) -or (Test-Path $assoc) -or (Test-Path "$dir\workyt-ultra.exe")) {
    throw "Désinstallation de test incomplète dans $dir."
}
if (!(Test-Path $testFile)) { throw 'Fiche de test absente.' }
if ((Get-FileHash $testFile).Hash -ne (Get-FileHash "$PSScriptRoot\..\..\docs\exemples\formes-workyt.wkt").Hash) { throw 'La fiche a été modifiée.' }
Remove-Item -LiteralPath $testFile
if (!(Get-ChildItem -LiteralPath $dir -Force)) { [IO.Directory]::Delete($dir, $false) }
Write-Output "Installation animée, raccourci Bureau, mise à jour silencieuse, ouverture, désinstallation et conservation de la fiche vérifiées ($Tag)."

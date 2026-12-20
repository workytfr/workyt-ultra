# Vérifications sans connexion Azure, sans certificat privé et sans acte de signature.
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\signing.ps1"
function Confirm-Rejection([scriptblock]$Check,[string]$Pattern) {
    try { & $Check } catch {
        if ($_.Exception.Message -notmatch $Pattern) { throw }
        return
    }
    throw "Refus attendu pour $Pattern"
}
$cert = [pscustomobject]@{status='Active';subjectName='CN=WORKYT, O=WORKYT, C=FR'}
$properties = [pscustomobject]@{profileType='PublicTrust';status='Active';provisioningState='Succeeded';certificates=@($cert)}
Assert-WorkytProfile $properties 'Workyt'
Confirm-Rejection { Assert-WorkytProfile $properties 'Autre' } 'nom légal'
$properties.profileType = 'PublicTrustTest'
Confirm-Rejection { Assert-WorkytProfile $properties 'Workyt' } 'Public Trust'
$properties.profileType = 'PublicTrust'
$properties.status = 'Disabled'
Confirm-Rejection { Assert-WorkytProfile $properties 'Workyt' } 'Public Trust'
$properties.status = 'Active'
Confirm-Rejection { New-WorkytSigningConfig -Account 'test' } 'ensemble'
Confirm-Rejection { New-WorkytSigningConfig -Certificate 'test' -Account 'test' -Profile 'test' } 'ensemble'
Confirm-Rejection { New-WorkytSigningConfig -Account 'test' -Profile 'test' -ExpectedPublisher 'NotWorkyt' } 'identifier Workyt'
Confirm-Rejection { Assert-WorkytSignature "$PSScriptRoot\..\..\target\release\workyt-ultra.exe" 'Workyt' } 'Signature absente'
if (New-WorkytSigningConfig) { throw 'Configuration inattendue.' }

# Doubles des lectures ARM et du téléchargement. Tous les noms sont fictifs.
function az {
    $global:LASTEXITCODE = 0
    if ($args[0] -eq 'resource') {
        return '[{"name":"exemple","location":"westeurope","id":"/subscriptions/example/accounts/exemple"}]'
    }
    if ($args[0] -ne 'rest' -or "$args" -notlike '*certificateProfiles/public?api-version=2025-10-13*') {
        throw "Lecture ARM imprévue"
    }
    return (@{properties=$properties} | ConvertTo-Json -Depth 5)
}
function Get-WorkytDlib([string]$Stage) { return "$Stage\mock.dll" }
$stage = New-Item -ItemType Directory -Path "$PSScriptRoot\..\..\target\signature-test-$([guid]::NewGuid())"
Confirm-Rejection { New-WorkytSigningConfig -Account 'missing' -Profile 'public' -ExpectedPublisher 'Workyt' } 'introuvable'
$file = New-WorkytSigningConfig -Stage $stage.FullName -Account 'exemple' -Profile 'public' -ExpectedPublisher 'Workyt'
$config = Get-Content $file -Raw | ConvertFrom-Json
$metadata = Get-Content $config.Metadata -Raw | ConvertFrom-Json
if ($metadata.Endpoint -ne 'https://weu.codesigning.azure.net' -or $metadata.CertificateProfileName -ne 'public' -or
    $metadata.CodeSigningAccountName -ne 'exemple' -or $metadata.ExcludeCredentials -contains 'AzureCliCredential') {
    throw 'Métadonnées Azure incorrectes.'
}
Write-Output 'Contrôles de signature hors ligne réussis.'

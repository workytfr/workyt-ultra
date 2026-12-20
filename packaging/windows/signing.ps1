# Signatures Authenticode de Workyt Ultra. Les clés restent dans Azure ou dans le magasin Windows.
function Get-WorkytDlib([string]$Stage) {
    $runtime = & dotnet --list-runtimes
    if (!($runtime -match '^Microsoft\.NETCore\.App 10\.')) { throw 'Installer le runtime .NET 10 x64.' }
    $version = '1.0.151'
    $sha256 = '35375A4BC4E1102DA729FC3D8D9925F774C3BAAE6B8B7FF6398D948CA9AB0D8A'
    $package = "$Stage\client.zip"
    $url = "https://api.nuget.org/v3-flatcontainer/microsoft.artifactsigning.client/$version/microsoft.artifactsigning.client.$version.nupkg"
    & curl.exe -fsSL --max-time 90 --output $package $url
    if ($LASTEXITCODE -ne 0 -or (Get-FileHash $package).Hash -ne $sha256) {
        throw 'Archive Microsoft.ArtifactSigning.Client non vérifiée.'
    }
    Expand-Archive -LiteralPath $package -DestinationPath "$Stage\client"
    $dlib = "$Stage\client\bin\x64\Azure.CodeSigning.Dlib.dll"
    $sig = Get-AuthenticodeSignature -LiteralPath $dlib
    if ($sig.Status -ne 'Valid' -or $sig.SignerCertificate.Subject -notmatch 'O=Microsoft Corporation,') {
        throw 'Signature Microsoft du client Azure non valide.'
    }
    return $dlib
}

function Assert-WorkytProfile($Properties, [string]$ExpectedPublisher) {
    if ($Properties.profileType -ne 'PublicTrust' -or $Properties.status -ne 'Active' -or $Properties.provisioningState -ne 'Succeeded') {
        throw 'Un profil Azure Public Trust actif et approuvé est requis.'
    }
    foreach ($cert in $Properties.certificates) {
        if ($cert.status -ne 'Active') { continue }
        $subject = [System.Security.Cryptography.X509Certificates.X500DistinguishedName]::new($cert.subjectName)
        $flags = [System.Security.Cryptography.X509Certificates.X500DistinguishedNameFlags]::UseNewLines
        $names = @($subject.Decode($flags) -split '\r?\n' | Where-Object { $_ -match '^CN=' })
        if ($names.Count -ne 1 -or $names[0].Substring(3).Trim('"') -ne $ExpectedPublisher) {
            throw 'Le certificat du profil Azure ne correspond pas au nom légal attendu.'
        }
    }
}

function New-WorkytSigningConfig {
    param([string]$Stage,[string]$Tool,[string]$Certificate,[string]$Account,[string]$Profile,[string]$ExpectedPublisher)
    if (!$Certificate -and !$Account -and !$Profile) { return }
    if (($Certificate -and ($Account -or $Profile)) -or (!$Certificate -and (!$Account -or !$Profile))) {
        throw 'Utiliser -Certificate seul ou fournir ensemble -ArtifactAccount et -ArtifactProfile.'
    }
    if ($ExpectedPublisher -notmatch '(?i)\bWorkyt\b') { throw 'Le nom légal attendu doit identifier Workyt.' }
    $config = @{ SignTool=$Tool; Certificate=$Certificate; Publisher=$ExpectedPublisher }
    if ($Certificate) {
        if ($Certificate -notmatch '^[0-9a-f]{40}$') { throw 'Empreinte de certificat incorrecte.' }
        $cert = Get-Item -LiteralPath "Cert:\CurrentUser\My\$Certificate" -ErrorAction Stop
        $name = $cert.GetNameInfo([System.Security.Cryptography.X509Certificates.X509NameType]::SimpleName,$false)
        if ($name -ne $ExpectedPublisher -or !$cert.HasPrivateKey -or $cert.NotAfter -lt (Get-Date) -or
            $cert.NotBefore -gt (Get-Date) -or '1.3.6.1.5.5.7.3.3' -notin $cert.EnhancedKeyUsageList.ObjectId) {
            throw 'Vérifier le nom de Workyt, la validité, la clé privée et la capacité de signature de code.'
        }
    } else {
        if ($Account -notmatch '^[a-z0-9-]{3,24}$' -or $Profile -notmatch '^[a-z0-9_-]{1,100}$') {
            throw 'Nom de compte ou de profil Azure invalide.'
        }
        $accounts = & az resource list --resource-type Microsoft.CodeSigning/codeSigningAccounts --only-show-errors --output json
        if ($LASTEXITCODE -ne 0) { throw 'Lecture Azure impossible. Vérifier la session Azure CLI.' }
        $found = @($accounts | ConvertFrom-Json | ForEach-Object { $_ } | Where-Object name -eq $Account)
        if ($found.Count -ne 1) { throw "Compte Artifact Signing $Account introuvable dans la souscription active." }
        $resource = $found[0]
        $regions = @{westeurope='weu';northeurope='neu';polandcentral='plc';switzerlandnorth='swn';eastus='eus';westus='wus';westus2='wus2';westus3='wus3';centralus='cus';northcentralus='ncus';southcentralus='scus';westcentralus='wcus';japaneast='jpe';koreacentral='krc';brazilsouth='brs'}
        $region = $regions[$resource.location]
        if (!$region) { throw 'Région Artifact Signing non configurée.' }
        $url = "https://management.azure.com$($resource.id)/certificateProfiles/${Profile}?api-version=2025-10-13"
        $result = & az rest --method get --url $url --only-show-errors --output json
        if ($LASTEXITCODE -ne 0) { throw 'Impossible de lire le profil de certificat Azure.' }
        Assert-WorkytProfile ($result | ConvertFrom-Json).properties $ExpectedPublisher
        $config.Dlib = Get-WorkytDlib $Stage
        $config.Metadata = "$Stage\metadata.json"
        $metadata = @{
            Endpoint="https://$region.codesigning.azure.net"
            CodeSigningAccountName=$Account
            CertificateProfileName=$Profile
            ExcludeCredentials=@('EnvironmentCredential','ManagedIdentityCredential','WorkloadIdentityCredential',
                'SharedTokenCacheCredential','VisualStudioCredential','VisualStudioCodeCredential',
                'AzurePowerShellCredential','AzureDeveloperCliCredential','InteractiveBrowserCredential')
        }
        [IO.File]::WriteAllText($config.Metadata, ($metadata | ConvertTo-Json), [Text.UTF8Encoding]::new($false))
    }
    $path = "$Stage\signing.json"
    $config | ConvertTo-Json | Set-Content -LiteralPath $path -Encoding utf8
    return $path
}

function Assert-WorkytSignature([string]$FilePath,[string]$Publisher) {
    $signed = Get-AuthenticodeSignature -LiteralPath $FilePath
    if ($signed.Status -ne 'Valid' -or !$signed.TimeStamperCertificate) {
        throw "Signature absente, non valide ou non horodatée sur $FilePath."
    }
    $name = $signed.SignerCertificate.GetNameInfo([System.Security.Cryptography.X509Certificates.X509NameType]::SimpleName,$false)
    if ($name -ne $Publisher) { throw "Éditeur inattendu pour $FilePath." }
}

function Invoke-WorkytSignature([string]$Settings,[string]$FilePath) {
    $config = Get-Content -LiteralPath $Settings -Raw -Encoding utf8 | ConvertFrom-Json
    $flags = @('sign','/fd','SHA256','/d','Workyt Ultra')
    if ($config.Certificate) {
        $flags += @('/sha1',$config.Certificate,'/tr','http://timestamp.digicert.com')
    } else {
        $flags += @('/dlib',$config.Dlib,'/dmdf',$config.Metadata,'/tr','http://timestamp.acs.microsoft.com')
    }
    & $config.SignTool @flags /td SHA256 $FilePath | Out-Host
    if ($LASTEXITCODE -ne 0) { throw "Signature impossible pour $FilePath." }
    & $config.SignTool verify /pa /all /tw $FilePath | Out-Host
    if ($LASTEXITCODE -ne 0) { throw "Échec de vérification pour $FilePath." }
    Assert-WorkytSignature $FilePath $config.Publisher
}

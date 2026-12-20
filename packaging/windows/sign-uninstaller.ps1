param([Parameter(Mandatory)][string]$Settings,[Parameter(Mandatory)][string]$FilePath)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\signing.ps1"
Invoke-WorkytSignature $Settings $FilePath

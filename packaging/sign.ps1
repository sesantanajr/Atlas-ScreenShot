<#
.SYNOPSIS
    Signs a file with Azure Artifact Signing and checks the result. The names of the account come from the environment:
    SIGNING_ENDPOINT, SIGNING_ACCOUNT, SIGNING_PROFILE and the AZURE_* values of the identity.
#>
param([Parameter(Mandatory)][string]$File)

$ErrorActionPreference = "Stop"
$File = (Resolve-Path $File).Path
if (-not (Get-Module -ListAvailable TrustedSigning)) {
    Install-Module -Name TrustedSigning -RequiredVersion 0.5.8 -Scope CurrentUser -Force -AllowClobber
}
Invoke-TrustedSigning -Endpoint $env:SIGNING_ENDPOINT -CodeSigningAccountName $env:SIGNING_ACCOUNT `
    -CertificateProfileName $env:SIGNING_PROFILE -Files $File -FileDigest SHA256 `
    -TimestampRfc3161 "http://timestamp.acs.microsoft.com" -TimestampDigest SHA256
$signature = Get-AuthenticodeSignature -FilePath $File
if ($signature.Status -ne "Valid") { throw "$File`: $($signature.Status) $($signature.StatusMessage)" }
Write-Host "Signed by $($signature.SignerCertificate.Subject)"

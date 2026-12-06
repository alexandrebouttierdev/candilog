# Signature Authenticode d'un binaire Windows, appelée par `tauri build` pour chaque fichier
# à signer (`bundle.windows.signCommand`, posé par `.github/workflows/release.yml`).
#
# Le script ne connaît aucun fournisseur : la commande vient de la variable du dépôt
# `WINDOWS_SIGN_COMMAND`, une ligne PowerShell où `{file}` désigne le binaire, et ses
# secrets des variables d'environnement `WINDOWS_SIGN_SECRET_1` à `_3`. Exemples et
# procédure : docs/RELEASES.md, « Signature de code ».
#
# Après la commande, la signature est contrôlée : un fichier qui n'en porte pas de valide,
# ou sans horodatage, fait échouer le build plutôt que de partir « silencieusement non
# signé ».
param(
    [Parameter(Mandatory = $true)]
    [string] $File
)

$ErrorActionPreference = 'Stop'

$template = $env:WINDOWS_SIGN_COMMAND
if ([string]::IsNullOrWhiteSpace($template)) {
    throw 'WINDOWS_SIGN_COMMAND est vide : rien ne permet de signer.'
}
if (-not $template.Contains('{file}')) {
    throw 'WINDOWS_SIGN_COMMAND doit désigner le binaire par {file}.'
}
if (-not (Test-Path -LiteralPath $File -PathType Leaf)) {
    throw "Fichier à signer introuvable : $File"
}

# Le chemin est passé entre apostrophes PowerShell : aucun caractère n'y est interprété.
$quoted = "'" + $File.Replace("'", "''") + "'"
$command = $template.Replace('{file}', $quoted)

Write-Output "Signature de $File"
$global:LASTEXITCODE = 0
Invoke-Expression $command
if ($LASTEXITCODE -ne 0) {
    throw "La commande de signature a échoué (code $LASTEXITCODE) pour $File."
}

$signature = Get-AuthenticodeSignature -LiteralPath $File
if ($signature.Status -ne 'Valid') {
    throw "Signature invalide pour ${File} : $($signature.Status) ($($signature.StatusMessage))."
}
# Sans horodatage, la signature cesserait d'être valide à l'expiration du certificat.
if ($null -eq $signature.TimeStamperCertificate) {
    throw "Signature sans horodatage pour $File."
}
Write-Output "Signé par $($signature.SignerCertificate.Subject)"

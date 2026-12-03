# Code Signing Policy

## Why Windows SmartScreen warns on unsigned MSI installers
Windows SmartScreen and Microsoft Edge display an *"uncommonly downloaded / verify you trust..."* warning when an `.msi` or `.exe` does not carry an Authenticode code-signing signature backed by a trusted CA or established reputation.

## Supported Signing Backends in GitHub Actions
The release pipeline (`.github/workflows/build.yml`) supports automatic SHA-256 RFC-3161 timestamped Authenticode signing for **both** `AtlasScreenShot.exe` and `Atlas-ScreenShot-<version>-x64.msi` when repository variables and secrets are configured:

1. **Azure Artifact Signing (Trusted Signing):**
   - Repository variables: `SIGNING_ENDPOINT`, `SIGNING_ACCOUNT`, `SIGNING_PROFILE`
   - Repository secrets: `AZURE_TENANT_ID`, `AZURE_CLIENT_ID`, `AZURE_CLIENT_SECRET`
2. **SignPath Foundation (free for open-source projects):**
   - Repository variables: `SIGNPATH_ORGANIZATION_ID`, `SIGNPATH_PROJECT_SLUG`, `SIGNPATH_SIGNING_POLICY_SLUG`, `SIGNPATH_ARTIFACT_CONFIGURATION`
   - Repository secret: `SIGNPATH_API_TOKEN`

## Enterprise Intune Deployment (Zero SmartScreen Prompts)
When deployed via **Microsoft Intune** (Line-of-Business MSI or Win32 app in `System` context), installations run silently via `msiexec /qn` with zero interactive SmartScreen prompts for end users. You can also verify every download using `SHA256SUMS.txt` and GitHub build provenance attestations (`gh attestation verify`).

# Code signing policy

Atlas is ready for two independent signatures, which answer different questions. **Neither is in use yet:** every release so far went out without them, and updates are checked by SHA-256, as in 1.x.

| Signature | Who checks it | What it proves |
| --- | --- | --- |
| **Authenticode**, on `AtlasScreenShot.exe` and on the MSI | Windows, SmartScreen, antivirus and application control | Who published the file |
| **Release signature**, in `SHA256SUMS.txt.sig` | Atlas itself, before it installs an update | That the release came from the holder of the project's key, even if the GitHub account were taken over |

## Authenticode

The [release workflow](.github/workflows/build.yml) signs the program and the installer with **Azure Artifact Signing** (formerly Trusted Signing), with a SHA-256 timestamp, and stops if Windows does not consider the signature valid. It does so when the repository has these secrets:

- `AZURE_SIGNING_ENDPOINT`, `AZURE_SIGNING_ACCOUNT`, `AZURE_SIGNING_PROFILE`
- `AZURE_TENANT_ID`, `AZURE_CLIENT_ID`, `AZURE_CLIENT_SECRET`

Without them, the release goes out unsigned, and Windows may show "Windows protected your PC" when somebody opens a file downloaded with the browser. Installations made by Intune, by Group Policy or by the updater of Atlas do not show that message.

Azure does not accept publishers of every country, and Brazil is not on its list. The alternatives are [SignPath Foundation](https://signpath.org), which signs open-source projects for free, and a certificate from an authority. Each one would need its own step in the workflow. [docs/PUBLICACAO.md](docs/PUBLICACAO.md) compares the three (in Portuguese).

## Release signature

ECDSA P-256 over the exact bytes of `SHA256SUMS.txt`. The public keys are in [`crates/core/update-keys.txt`](crates/core/update-keys.txt); the private one is known only to the maintainer and to the `ATLAS_SIGNING_KEY` secret. Once a version with a public key is installed, it refuses any release without a valid signature. How to create and replace the key is in [docs/PUBLICACAO.md](docs/PUBLICACAO.md) (in Portuguese).

## Check a download yourself

The hash, against the line of the file in `SHA256SUMS.txt`:

```powershell
Get-FileHash .\Atlas-ScreenShot-2.0.2-x64.msi
```

The origin: which commit and which workflow of this repository built the file, with the [GitHub CLI](https://cli.github.com):

```powershell
gh attestation verify .\Atlas-ScreenShot-2.0.2-x64.msi -R sesantanajr/Atlas-ScreenShot
```

## Roles

| Role | Who |
| --- | --- |
| Author, reviewer and approver of releases | Sergio Sant'Ana Júnior, [Jornada 365](https://jornada365.cloud) |

Only the workflow of this repository, started by a version tag, builds what is published.

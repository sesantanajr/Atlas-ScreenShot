# Contributing to Atlas ScreenShot

Thank you for your interest in contributing to **Atlas ScreenShot**!

## How to Build Locally (Windows 10 / 11)
1. Install **.NET 8 SDK** (or newer) and **WiX Toolset v5** (`dotnet tool install --global wix --version 5.0.2`).
2. Run unit tests:
   ```powershell
   dotnet test tests/AtlasScreenShot.Tests -c Release
   ```
3. Build the application:
   ```powershell
   dotnet build Atlas-ScreenShot.sln -c Release
   ```
4. Build the MSI installer (the same commands the CI runs, in `.github/workflows/build.yml`). The MSI takes the
   self-contained, non single-file publish of both programs:
   ```powershell
   $v = '1.2.7'
   dotnet publish src/AtlasScreenShot/AtlasScreenShot.csproj -c Release -r win-x64 --self-contained true -p:PublishSingleFile=false -p:Version=$v -o publish/msi
   dotnet publish src/AtlasGuardian/AtlasGuardian.csproj -c Release -r win-x64 --self-contained true -p:PublishSingleFile=false -p:Version=$v -o publish/msi
   wix extension add -g WixToolset.UI.wixext/5.0.2
   wix build packaging/msi/AtlasScreenShot.wxs -ext WixToolset.UI.wixext -culture pt-BR -arch x64 -pdbtype none -b "PublishDir=$((Resolve-Path publish/msi).Path)" -d Version=$v -o "dist/Atlas-ScreenShot-$v-x64.msi"
   ```
   WiX only runs on Windows. The CI also installs this MSI silently, upgrades the published release to it and
   runs a silent update through the `AtlasScreenShot-Updater` task: see the workflow before changing the installer.

## Localization & ADMX Guidelines
- Any new UI string must be added to all three files: `Strings.pt-BR.json`, `Strings.es-ES.json`, and `Strings.en-US.json`.
- Any new ADMX policy must keep registry paths under `Software\Policies\AtlasScreenShot` and include matching localized text in `pt-BR`, `es-ES`, and `en-US` `.adml` files.
- Run `python3 tools/validate_repo.py` and `dotnet test` before opening a Pull Request.

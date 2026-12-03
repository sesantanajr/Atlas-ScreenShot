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
   dotnet build src/AtlasScreenShot/AtlasScreenShot.csproj -c Release
   ```
4. Build the MSI installer:
   ```powershell
   wix build packaging/msi/AtlasScreenShot.wxs -arch x64 -d Version=1.0.0 -d PublishDir=src/AtlasScreenShot/bin/Release/net48 -o dist/Atlas-ScreenShot-1.0.0-x64.msi
   ```

## Localization & ADMX Guidelines
- Any new UI string must be added to all three files: `Strings.pt-BR.json`, `Strings.es-ES.json`, and `Strings.en-US.json`.
- Any new ADMX policy must keep registry paths under `Software\Policies\AtlasScreenShot` and include matching localized text in `pt-BR`, `es-ES`, and `en-US` `.adml` files.
- Run `python3 tools/validate_repo.py` and `dotnet test` before opening a Pull Request.

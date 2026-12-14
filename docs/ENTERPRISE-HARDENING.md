# Enterprise policy and update changes (v1.2.6)

- **Stable releases only.** There is no update channel any more: the app installs only the stable GitHub release marked *latest* (no drafts, no pre-releases, no tags with a pre-release suffix such as `-beta` or `-rc`). Saved `Preview`/`Beta` values and the old `UpdateChannel` policy are read as `Stable`. The `UpdateChannel` policy was removed from the ADMX (49 policies, template revision `1.26`): in Intune, remove it from configuration profiles before replacing the imported ADMX; with GPO, replace the ADMX/ADML files in the central store.
- **HKLM wins, primary shortcut included.** Device (HKLM) policies take precedence over user (HKCU) policies. The primary shortcut preset and the custom primary shortcut count as one setting, so a user policy cannot replace the device's PrintScreen shortcut.
- **Always enforced.** Shortcut policies and exit/Guardian protection policies (`ProtectionProfile`, `PreventUserExit`, `EnableWatchdogGuardian`, `ProtectProcessDacl`) stay enforced in `SeedDefaults` mode; the other policies keep seed semantics. `AtlasGuardian.exe` follows the same rule.
- **Conflicting shortcuts.** When two actions use the same key combination, a shortcut managed by policy wins over a local one and the conflict is shown in the shortcut engine status (`Conflicts: n`). Two managed shortcuts sharing a combination are a configuration error: the first one wins.
- **Shortcut engine status.** `RegisterHotKey` and low-level keyboard hook availability are reported, not proven end to end with a physical keyboard. Reserved Windows shortcuts, the secure desktop, firmware-only Fn keys and conflicting software cannot be guaranteed. A shortcut registered with Windows fires once per key press, not again while the keys are held.
- **Exit protection.** `PreventUserExit` controls ordinary exit in the application. Guardian recovery is separate, and administrative maintenance (install, update, uninstall), Windows shutdown and logoff remain available. This is not tamper-proof security.
- **Corporate branding.** Company name, subtitle, local logo, support label and support URL (Settings → Identity, Tray & HUD). Managed fields are locked and never overwrite the user's own values. Deploy the logo to a read-only local folder first, e.g. `%ProgramData%\Company\Atlas\logo.png`; UNC paths are rejected and the file must be up to 5 MB. `CustomAppSubtitle` and `CustomLogoPath` can also be seeded from `HKLM\Software\AtlasScreenShot\Defaults`.
- **Shared PCs.** The app and `AtlasGuardian.exe` only consider the copy running in their own Windows session (fast user switching, Remote Desktop).

## Acceptance checklist before release

CI covers the first item and the upgrade from the latest published release; the others need a pilot device.

- Build and run tests on Windows; validate all three ADML resources and import to a pilot Intune tenant.
- Standard user on Windows 10/11: test each physical shortcut, a conflicting shortcut, policy removal, restart, lock/unlock, RDP and multiple sessions.
- Test ordinary closing, tray exit, allowed administrative uninstall/update, shutdown and logoff; verify Guardian recovery independently.
- Test the upgrade with legacy Preview settings, confirm only the stable release is offered, and that pre-release/draft metadata is rejected. Verify corporate mirror behavior and SHA-256 validation.
- Deploy a valid and an invalid corporate logo; test all three locales, theme, policy lock and removal; verify user preferences remain unchanged.
- Validate SYSTEM detection vs. interactive functional health; no production deployment or release until the pilot passes.

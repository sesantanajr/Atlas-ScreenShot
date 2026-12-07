# Enterprise policy and branding changes (review candidate)

- Production update releases only. Existing UpdateChannel values are migrated to Stable; remove obsolete assignments before replacing imported Intune ADMX. No new update-channel policy or selector.
- HKLM takes precedence over HKCU, including primary preset/custom shortcut as one setting. Configured shortcut and exit/Guardian policies remain enforced in SeedDefaults. Other appearance preferences retain seed semantics.
- Conflicting bindings prefer explicitly managed shortcuts over local shortcuts; two managed bindings sharing a combination remain a configuration error (first binding wins and a conflict is displayed).
- RegisterHotKey and low-level keyboard hook availability are reported, not an end-to-end proof of physical keyboard input. Reserved Windows shortcuts, secure desktop, firmware-only Fn keys and conflicting software cannot be guaranteed.
- PreventUserExit controls ordinary exit in the application. Guardian recovery is separate, and administrative maintenance, Windows shutdown and logoff must remain available. This is not tamper-proof security.
- Personalization fields: company, subtitle, local logo, support label and URL. Managed fields are locked. Deploy the logo first to a read-only location, e.g. %ProgramData%\\Company\\Atlas\\logo.png. PNG/JPEG/ICO up to 10 MB; no UNC paths. Configure the existing Company Branding and Company Support policies in device scope.

## Acceptance checklist before release
- Build and run tests on Windows; validate all three ADML resources and import to a pilot Intune tenant.
- Standard user Windows 10/11: test each physical shortcut, conflicting shortcut, policy removal, restart, lock/unlock, RDP and multiple sessions.
- Test ordinary closing, tray exit, allowed administrative uninstall/update, shutdown and logoff; verify Guardian recovery independently.
- Test upgrade with legacy Preview settings, confirm only stable release, and reject prerelease/draft metadata. Verify corporate mirror behavior and signed package/hash validation.
- Deploy valid/invalid corporate logo; test all three locales, theme, policy lock and removal; verify user preferences remain unchanged.
- Validate SYSTEM detection vs. interactive functional health; no production deployment or release until pilot passes.

<p align="center">
  <strong>🇺🇸 English</strong> · <a href="Politicas-Passo-a-Passo">🇧🇷 Português (Brasil)</a> · <a href="Directivas-Paso-a-Paso">🇪🇸 Español</a>
</p>

> [Manual](Home) › [Enterprise](Enterprise-Intune-and-ADMX-Policies) › **Policies: step by step**

# Policies: step by step

From the file you download to the rule working on the computer of each person. Choose your path:

| You manage with | Follow |
| --- | --- |
| Microsoft Intune | [Part A](#part-a-intune) |
| Group Policy, in a domain or on a single computer | [Part B](#part-b-group-policy) |
| Another MDM, or Intune without importing the template | [Part C](#part-c-oma-uri) |

Then [check that it arrived](#check-that-it-arrived) and copy one of the [recipes](#recipes). What each policy does is in the [reference](Policy-Reference).

## Before you begin

1. On the [page of the latest version](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest), download `Atlas-ScreenShot-<version>-admx-policies.zip` and extract it. You will use the `admx` folder:

   | File | What for |
   | --- | --- |
   | `AtlasScreenShot.admx` | The policies |
   | `en-US\AtlasScreenShot.adml` | The texts in English, the only ones that Intune accepts |
   | `pt-BR` and `es-ES` | The texts in Portuguese and Spanish, for Group Policy |

2. Set apart a pilot group, with a few computers.
3. Atlas can be installed before or after the policies: they work as soon as both are on the computer. The default values, which people can change, need version 2.0.2 or newer. Earlier versions ignore them.

### Computer or user?

Each policy exists in both places. When in doubt, use **computer**: it applies to everybody who signs in to it, wins over the one of the user, and is the only one that the [updates](#updates-under-control) follow. Use **user** when the rule belongs to a team, on any computer it uses.

## Part A: Intune

You need the role **Policy and Profile Manager**. The screens of each step are on the [page from Microsoft](https://learn.microsoft.com/intune/device-configuration/settings-catalog/import-custom-admx-templates).

### 1. Import the template

1. Open the [Intune admin center](https://intune.microsoft.com).
2. Go to **Devices › Manage devices › Configuration**, open the **Import ADMX** tab and select **Import**.
3. In **ADMX file**, choose `AtlasScreenShot.admx`.
4. In **ADML file for the default language**, choose the one in the `en-US` folder.
5. Select **Next** and then **Create**.
6. Select **Refresh** until the status shows **Available**.

### 2. Create the profile

1. In **Devices › Manage devices › Configuration**, select **Create › New policy**.
2. In **Platform**, choose **Windows 10 and later**. In **Profile type**, choose **Templates › Imported Administrative templates (Preview)**. Select **Create**.
3. Give it a name, for example `Atlas ScreenShot: company baseline`, and go on.
4. In **Configuration settings**, open **Computer Configuration › Atlas ScreenShot**.
5. Open a policy, choose **Enabled**, fill in the fields and confirm. The ones that say “optional” can stay empty. Start with a [recipe](#recipes).
6. In **Assignments**, choose the pilot group: of **devices** for policies of the computer, of **users** for the ones of the user.
7. Review it and select **Create**.

### 3. Do not wait for the synchronization

Intune notifies the computers that are on and, other than that, each one asks about every 8 hours. To test now, on the computer, open **Settings › Accounts › Access work or school**, select your organization, **Info** and **Sync**.

### When there is a new template

The names and the values of the policies never change, and the old template keeps working with the new Atlas. Replace it only if you need a new policy. Intune does not replace a template that is in use: write down what the profile defines, delete the profile, delete the template, import the new one and create the profile again. Do it all at once: until the new profile arrives, the computers that sync are without the rules.

## Part B: Group Policy

### In a domain

1. Copy `AtlasScreenShot.admx` and the language folders to the central store:

   ```text
   \\contoso.com\SYSVOL\contoso.com\Policies\PolicyDefinitions
   ```

   If that folder does not exist, do not create it only for Atlas, because the editor would stop showing the other templates. Copy them to `C:\Windows\PolicyDefinitions` on the computer where you edit the policies.
2. Open **Group Policy Management** (`gpmc.msc`), create an object and link it to the organizational unit of the computers.
3. Edit the object and open **Computer Configuration › Policies › Administrative Templates › Atlas ScreenShot**.
4. Open a policy, choose **Enabled**, fill in the fields and select **OK**.

### On a single computer

Good for trying a policy before taking it to the company. It needs Windows Pro, Enterprise or Education.

1. Open PowerShell as an administrator. The templates already come with Atlas:

   ```powershell
   Copy-Item "$env:ProgramFiles\Atlas ScreenShot\Policies\*" "$env:WINDIR\PolicyDefinitions" -Recurse -Force
   ```

2. Open the editor:

   ```powershell
   gpedit.msc
   ```

3. Open **Computer Configuration › Administrative Templates › Atlas ScreenShot**.

   ![Atlas ScreenShot folder in the Local Group Policy Editor](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/en-US/gpedit-folder.png)

4. Open a policy, choose **Enabled**, fill in the fields and select **OK**. The text on the right says what changes in each state.

   ![Language of the application policy, enabled](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/en-US/gpedit-language.png)

Of the 53 policies, 36 also exist as a default value. They are in the folder **Default values (people can change them)**:

![Default values folder in the Local Group Policy Editor](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/en-US/gpedit-defaults.png)

An Atlas that is open obeys at once. To avoid waiting on another computer of the domain, run `gpupdate /force` on it.

## Part C: OMA-URI

Use it when the tool does not import templates. It takes one item for the template and one for each policy.

1. In Intune, in **Devices › Manage devices › Configuration**, create a policy for **Windows 10 and later** with **Templates › Custom**.
2. Add the template:

   | Field | Value |
   | --- | --- |
   | Name | `Atlas: template` |
   | OMA-URI | `./Device/Vendor/MSFT/Policy/ConfigOperations/ADMXInstall/AtlasScreenShot/Policy/AtlasScreenShotAdmx` |
   | Data type | String |
   | Value | The whole content of the file `AtlasScreenShot.admx` |

3. Add each policy. In the [reference](Policy-Reference), open **Registry and OMA-URI** and copy the address and the value. The type is String too.
4. Assign it to the pilot group.

Always write every field of the policy. If one is missing, Windows refuses the whole policy. An optional field that is empty goes with `value=""`. For a policy of the user, replace `./Device` with `./User` in its address; the one of the template does not change.

Before each version is published, the examples of the reference are applied and removed, one by one, in the component of Windows that receives the orders from Intune. The Intune portal itself is not part of that test: this is what the pilot group is for.

## Check that it arrived

On the computer of the person, the **Organization** page of Atlas shows the policies in effect, where each one came from and which ones the person can change. In kiosk mode that page does not exist: use the diagnosis.

![Organization page with the policies in effect](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/en-US/organization.png)

The diagnosis says the same in text. Run it as the person who is using the computer: when the system runs it, it only shows the policies of the computer.

```powershell
& "$env:ProgramFiles\Atlas ScreenShot\AtlasScreenShot.exe" --status | Out-String
```

| Field | What it says |
| --- | --- |
| `activePolicyCount` | Values that Atlas is following. A policy with three fields counts as three |
| `recommendedPolicyCount` | How many of them are default values, which people can change |
| `unknownPolicies` | Names that do not exist, almost always a typing mistake |
| `windowsOpensSnippingWithPrintScreen` | `true` if the key still opens the Snipping Tool; `null` if nobody ever changed that option of Windows |
| `protectionTaskEveryMinute` | `true` if Windows checks every minute that Atlas is open |

What Windows wrote:

```powershell
Get-ItemProperty "HKLM:\Software\Policies\AtlasScreenShot", "HKLM:\Software\Policies\AtlasScreenShot\Recommended" -ErrorAction SilentlyContinue
```

## Recipes

The names are the ones in the **Atlas ScreenShot** folder, with the name in the registry beside them. Where nothing else is said, the state is **Enabled**.

### Language

| I want | Policy | Value |
| --- | --- | --- |
| A fixed language that nobody changes | Appearance and language › **Language of the application** (`AppLanguage`) | The language |
| The language of Windows, and nobody changes it | The same one | **Same as Windows** |
| A language to begin with, which people can change | Default values (people can change them) › Appearance and language › **Language of the application** | The language |
| Each person to choose | None | |

With a fixed language, the option appears with a padlock, and `--language` is refused. When the policy goes away, what the person had chosen comes back.

### Atlas as the program of the Print Screen key

| Policy | Value | What for |
| --- | --- | --- |
| Capture and shortcuts › **Print Screen always opens Atlas** (`ForcePrintScreenKey`) | | The key belongs to Atlas. If somebody turns on the Snipping Tool in **Settings › Accessibility › Keyboard**, Atlas turns it off again |
| Capture and shortcuts › **Also capture with Win + Shift + S** (`InterceptWinShiftS`) | | The other shortcut of the Snipping Tool opens Atlas too |
| Capture and shortcuts › **Lock every shortcut** (`LockHotkeys`) | | Nobody changes the shortcuts in the application |
| Startup and files › **Start with Windows** (`StartWithWindows`) | | The key only works while Atlas is open |
| Keep Atlas always running › **Protection profile** (`ProtectionProfile`) | **2** | Atlas does not close |

![Print Screen always opens Atlas policy, enabled](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/en-US/gpedit-enabled.png)

In the Atlas of the person, the options appear with a padlock:

![Shortcuts page with the Print Screen key decided by the company](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/en-US/shortcuts-managed.png)

No policy of Windows itself has to change, not even **Make Print Screen key yieldable**: in the tests with Windows 11 25H2, Atlas opened with it in any state.

The Snipping Tool stays installed and opens from the Start menu. If your company does not want it, remove the **Snipping Tool** app with your management tool.

### Nobody closes Atlas

In **Keep Atlas always running**, enable **Protection profile** (`ProtectionProfile`) with the value **2**.

- **Exit Atlas** goes away from the menu of the tray, and the icon is always visible.
- Without administrator rights, the Task Manager answers **Access denied**.
- If Atlas is ended even so, it comes back in about a second; if everything is ended at once, in up to one minute.
- Shutting down Windows, signing out and updating stay normal.

An administrator can always stop Atlas, by removing the policy or uninstalling it. This is why the rule works when people use standard accounts.

### Protect data

All of them in **Markup and data protection**:

| Policy | Value | What for |
| --- | --- | --- |
| **Block saving to disk** (`DisableSaveToDisk`) | | Only copying |
| **Watermark on every capture** (`EnforceWatermark`) | | Shows whose picture it is |
| **Text of the watermark** (`WatermarkTemplate`) | `{user} · {machine} · {date} {time}` | |
| **Number of recent captures** (`MaxHistoryItems`) | `0` | Nothing stays in memory |
| **Turn off text reading (OCR)** (`DisableOcr`) | | Optional |

### The brand of the company

In **Branding and interface**, enable **Name and logo of the company** and **Support button**. The logo has to be on a disk of the computer, in a folder that only administrators can change.

### Updates under control

In **Updates**, always in the configuration of the **computer**:

| I want | Policy | Value |
| --- | --- | --- |
| Atlas to update itself | None | |
| To publish each version with Intune | **Allow updates by Atlas** (`EnableAutoUpdate`) | **Disabled** |
| To download from a server of the company | **Another update address** (`CustomUpdateUrl`) | `https://…` |

## If something does not work

| What you see | What to do |
| --- | --- |
| Intune refuses the template with a namespace error | The template was already imported. See [when there is a new template](#when-there-is-a-new-template) |
| The Atlas template does not appear in the editor | The `.admx` has to be in `PolicyDefinitions`, and the `.adml` in the folder of the language. Close the editor and open it again |
| The profile shows an error in an OMA-URI policy | A field is missing in the value, or the number is out of range. Copy the example of the reference |
| The registry has the value and Atlas does not obey | See `unknownPolicies` in `--status`, and the version of Atlas |
| People can change what should be locked | The policy is in the **Default values** folder, or **What the policies mean** is set to default values |
| Atlas can still be closed | The person is an administrator of the computer, or the profile is not `2`. With `1`, the task can be ended, and Atlas comes back in up to one minute |
| The computer received nothing from Intune | Synchronize it and look at the report of the profile. On the computer, open Event Viewer at **Applications and Services Logs › Microsoft › Windows › DeviceManagement-Enterprise-Diagnostics-Provider › Admin** |

---

| Previous | Home | Next |
| :--- | :---: | ---: |
| [← Enterprise: Intune and ADMX](Enterprise-Intune-and-ADMX-Policies) | [Manual](Home) | [Policy reference →](Policy-Reference) |

# Security policy

## Supported versions

Only the latest version receives fixes. Atlas updates itself, so most people already have it.

| Version | Supported |
| --- | --- |
| 2.x, the latest | Yes |
| 1.x | No. It updates itself to 2.x |

## Report a vulnerability

Do not open a public issue. Use [a private report](https://github.com/sesantanajr/Atlas-ScreenShot/security/advisories/new) or write to Sergio Sant'Ana Júnior on [LinkedIn](https://www.linkedin.com/in/sergiosantanacloud/). Portuguese, English and Spanish are fine.

Tell which version you used, what happens and how to repeat it. You get an answer within a week, and credit in the release notes if you want it.

## What matters most here

- **Updates.** Anything that makes Atlas install something that is not a release of this project. How it is protected: [ENTERPRISE-HARDENING.md](docs/ENTERPRISE-HARDENING.md#how-an-update-is-trusted).
- **Privileges.** Anything that lets a person without administrator rights do more through the scheduled tasks or the installer. What limits them: [ENTERPRISE-HARDENING.md](docs/ENTERPRISE-HARDENING.md#what-runs-as-the-system).
- **Captures.** Anything that sends them out of the computer, stores them when it should not, or shows what a redaction bar covers.
- **Policies.** Data protection policies that can be worked around inside Atlas.

An administrator ending or changing the program is expected, and so is using another capture tool. The [protection guide](docs/ENTERPRISE-HARDENING.md) explains those limits.

## What Atlas does on the network

It looks for updates on GitHub, or on the server your company defines, and downloads them. There is no telemetry, no account and no other connection.

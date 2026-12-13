using System;
using System.Linq;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Security.Cryptography.X509Certificates;

namespace Atlas.ScreenShot.Core
{
    /// <summary>Authenticode state of one file (EXE or MSI).</summary>
    public sealed class SignatureInfo
    {
        public bool IsValid { get; set; }
        public string Subject { get; set; } = string.Empty;
        public int WinVerifyTrustResult { get; set; }

        public static SignatureInfo Unsigned(int code = unchecked((int)0x800B0100)) => new SignatureInfo { IsValid = false, WinVerifyTrustResult = code };
    }

    public enum UpdateSignatureDecision
    {
        /// <summary>Package signed by the expected publisher.</summary>
        Trusted,
        /// <summary>Neither the running build nor a pin requires a signature (legacy unsigned channel): hash-only.</summary>
        AllowedUnsignedChannel,
        /// <summary>Package must be rejected.</summary>
        Rejected
    }

    /// <summary>
    /// Verifies Authenticode signatures with WinVerifyTrust and decides whether an update package may be installed.
    /// The SHA-256 in SHA256SUMS.txt only proves the download is intact; it comes from the same release, so it cannot
    /// prove WHO built the package. The signature check closes that gap:
    ///  * if a publisher subject is pinned at build time (MSBuild property UpdateSignerSubject), the package must be
    ///    validly signed by exactly that subject;
    ///  * otherwise, if the running executable is validly signed, the package must be signed by the SAME subject
    ///    (signer continuity: once a signed build is installed, unsigned or foreign packages are refused);
    ///  * only an unsigned running build without a pin accepts an unsigned package (legacy channel, hash-only).
    /// </summary>
    public static class AuthenticodeVerifier
    {
        public const string PinnedSubjectMetadataKey = "UpdateSignerSubject";

        /// <summary>Pure decision logic (unit-tested).</summary>
        public static UpdateSignatureDecision Decide(SignatureInfo current, SignatureInfo package, string pinnedSubject, out string reason)
        {
            current = current ?? SignatureInfo.Unsigned();
            package = package ?? SignatureInfo.Unsigned();

            string required = !string.IsNullOrWhiteSpace(pinnedSubject)
                ? pinnedSubject.Trim()
                : (current.IsValid ? current.Subject : null);

            if (string.IsNullOrWhiteSpace(required))
            {
                reason = package.IsValid
                    ? "Running build is unsigned and no publisher is pinned; package accepted on SHA-256 only."
                    : "Running build and package are unsigned; package accepted on SHA-256 only (legacy channel).";
                return UpdateSignatureDecision.AllowedUnsignedChannel;
            }

            if (!package.IsValid)
            {
                reason = $"Update package has no valid Authenticode signature (WinVerifyTrust 0x{package.WinVerifyTrustResult:X8}); expected publisher \"{required}\".";
                return UpdateSignatureDecision.Rejected;
            }

            if (!SubjectsMatch(required, package.Subject))
            {
                reason = $"Update package is signed by \"{package.Subject}\" but \"{required}\" is required.";
                return UpdateSignatureDecision.Rejected;
            }

            reason = $"Signed by expected publisher \"{package.Subject}\".";
            return UpdateSignatureDecision.Trusted;
        }

        /// <summary>Compares X.500 subjects ignoring RDN spacing and letter case.</summary>
        public static bool SubjectsMatch(string a, string b)
        {
            if (string.IsNullOrWhiteSpace(a) || string.IsNullOrWhiteSpace(b)) return false;
            return string.Equals(NormalizeSubject(a), NormalizeSubject(b), StringComparison.OrdinalIgnoreCase);
        }

        private static string NormalizeSubject(string s)
        {
            var parts = s.Split(',')
                .Select(p => p.Trim())
                .Where(p => p.Length > 0);
            return string.Join(",", parts);
        }

        public static string GetPinnedSubject()
        {
            try
            {
                return typeof(AuthenticodeVerifier).Assembly
                    .GetCustomAttributes<AssemblyMetadataAttribute>()
                    .FirstOrDefault(a => string.Equals(a.Key, PinnedSubjectMetadataKey, StringComparison.Ordinal))
                    ?.Value ?? string.Empty;
            }
            catch
            {
                return string.Empty;
            }
        }

        /// <summary>Verifies the Authenticode signature (full chain to a trusted root) and returns the signer subject.</summary>
        public static SignatureInfo Verify(string filePath)
        {
            if (string.IsNullOrWhiteSpace(filePath) || !OperatingSystem.IsWindows())
                return SignatureInfo.Unsigned();

            int result = WinVerifyTrustFile(filePath);
            var info = new SignatureInfo { WinVerifyTrustResult = result, IsValid = result == 0 };
            if (info.IsValid)
            {
                try
                {
#pragma warning disable SYSLIB0057
                    using (var cert = X509Certificate.CreateFromSignedFile(filePath))
#pragma warning restore SYSLIB0057
                    {
                        info.Subject = cert?.Subject ?? string.Empty;
                    }
                }
                catch
                {
                    info.IsValid = false;
                }
                if (string.IsNullOrWhiteSpace(info.Subject)) info.IsValid = false;
            }
            return info;
        }

        public static SignatureInfo VerifyCurrentProcess()
        {
            string exe = Environment.ProcessPath;
            return string.IsNullOrEmpty(exe) ? SignatureInfo.Unsigned() : Verify(exe);
        }

        // ---- WinVerifyTrust interop (blittable layouts, correct on x64 and ARM64) ----

        private static readonly Guid WintrustActionGenericVerifyV2 = new Guid("00AAC56B-CD44-11d0-8CC2-00C04FC295EE");
        private const uint WTD_UI_NONE = 2;
        private const uint WTD_REVOKE_NONE = 0;
        private const uint WTD_CHOICE_FILE = 1;
        private const uint WTD_STATEACTION_VERIFY = 1;
        private const uint WTD_STATEACTION_CLOSE = 2;
        private const uint WTD_REVOCATION_CHECK_CHAIN_EXCLUDE_ROOT = 0x00000080;
        private const uint WTD_DISABLE_MD2_MD4 = 0x00002000;

        [StructLayout(LayoutKind.Sequential)]
        private struct WINTRUST_FILE_INFO
        {
            public uint cbStruct;
            public IntPtr pcwszFilePath;
            public IntPtr hFile;
            public IntPtr pgKnownSubject;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct WINTRUST_DATA
        {
            public uint cbStruct;
            public IntPtr pPolicyCallbackData;
            public IntPtr pSIPClientData;
            public uint dwUIChoice;
            public uint fdwRevocationChecks;
            public uint dwUnionChoice;
            public IntPtr pFile;
            public uint dwStateAction;
            public IntPtr hWVTStateData;
            public IntPtr pwszURLReference;
            public uint dwProvFlags;
            public uint dwUIContext;
            public IntPtr pSignatureSettings;
        }

        [DllImport("wintrust.dll", ExactSpelling = true, SetLastError = false)]
        private static extern int WinVerifyTrust(IntPtr hwnd, ref Guid pgActionID, ref WINTRUST_DATA pWVTData);

        private static int WinVerifyTrustFile(string filePath)
        {
            IntPtr pPath = IntPtr.Zero;
            IntPtr pFileInfo = IntPtr.Zero;
            try
            {
                pPath = Marshal.StringToCoTaskMemUni(filePath);
                var fileInfo = new WINTRUST_FILE_INFO
                {
                    cbStruct = (uint)Marshal.SizeOf<WINTRUST_FILE_INFO>(),
                    pcwszFilePath = pPath
                };
                pFileInfo = Marshal.AllocCoTaskMem(Marshal.SizeOf<WINTRUST_FILE_INFO>());
                Marshal.StructureToPtr(fileInfo, pFileInfo, false);

                var data = new WINTRUST_DATA
                {
                    cbStruct = (uint)Marshal.SizeOf<WINTRUST_DATA>(),
                    dwUIChoice = WTD_UI_NONE,
                    fdwRevocationChecks = WTD_REVOKE_NONE,
                    dwUnionChoice = WTD_CHOICE_FILE,
                    pFile = pFileInfo,
                    dwStateAction = WTD_STATEACTION_VERIFY,
                    dwProvFlags = WTD_REVOCATION_CHECK_CHAIN_EXCLUDE_ROOT | WTD_DISABLE_MD2_MD4
                };

                var action = WintrustActionGenericVerifyV2;
                int result = WinVerifyTrust(new IntPtr(-1), ref action, ref data);

                data.dwStateAction = WTD_STATEACTION_CLOSE;
                try { WinVerifyTrust(new IntPtr(-1), ref action, ref data); } catch { }
                return result;
            }
            catch
            {
                return unchecked((int)0x80004005);
            }
            finally
            {
                if (pFileInfo != IntPtr.Zero) Marshal.FreeCoTaskMem(pFileInfo);
                if (pPath != IntPtr.Zero) Marshal.FreeCoTaskMem(pPath);
            }
        }
    }
}

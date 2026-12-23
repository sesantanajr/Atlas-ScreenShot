//! SHA-256 and ECDSA P-256 from Windows itself (CNG): no cryptography is implemented here.

use std::io::Read;

use windows::Win32::Security::Cryptography::*;
use windows::core::PCWSTR;

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}

pub fn unhex(s: &str) -> Option<Vec<u8>> {
    let s = s.trim();
    if !s.len().is_multiple_of(2) || !s.is_ascii() {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

pub fn sha256(data: &[u8]) -> [u8; 32] {
    sha256_reader(&mut &data[..]).expect("reading from memory")
}

pub fn sha256_reader(r: &mut dyn Read) -> std::io::Result<[u8; 32]> {
    let fail = |e: windows::Win32::Foundation::NTSTATUS| std::io::Error::other(format!("SHA-256: {:#x}", e.0));
    unsafe {
        let mut h = BCRYPT_HASH_HANDLE::default();
        let s = BCryptCreateHash(BCRYPT_SHA256_ALG_HANDLE, &mut h, None, None, 0);
        if s.is_err() {
            return Err(fail(s));
        }
        let result = (|| {
            let mut buf = vec![0u8; 1 << 18];
            loop {
                let n = r.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                let s = BCryptHashData(h, &buf[..n], 0);
                if s.is_err() {
                    return Err(fail(s));
                }
            }
            let mut out = [0u8; 32];
            let s = BCryptFinishHash(h, &mut out, 0);
            if s.is_err() { Err(fail(s)) } else { Ok(out) }
        })();
        let _ = BCryptDestroyHash(h);
        result
    }
}

struct Key(BCRYPT_KEY_HANDLE);

impl Drop for Key {
    fn drop(&mut self) {
        unsafe {
            let _ = BCryptDestroyKey(self.0);
        }
    }
}

const ALG: BCRYPT_ALG_HANDLE = BCRYPT_ECDSA_P256_ALG_HANDLE;

fn import(kind: PCWSTR, magic: u32, parts: &[u8]) -> Option<Key> {
    let mut blob = Vec::with_capacity(8 + parts.len());
    blob.extend_from_slice(&magic.to_le_bytes());
    blob.extend_from_slice(&32u32.to_le_bytes());
    blob.extend_from_slice(parts);
    let mut h = BCRYPT_KEY_HANDLE::default();
    unsafe { BCryptImportKeyPair(ALG, None, kind, &mut h, &blob, 0) }.is_ok().then_some(Key(h))
}

/// Checks a signature (r and s, 32 bytes each) of the SHA-256 of `message`. `public` is X and Y, 32 bytes each.
pub fn verify(public: &[u8], message: &[u8], signature: &[u8]) -> bool {
    if public.len() != 64 || signature.len() != 64 {
        return false;
    }
    let Some(k) = import(BCRYPT_ECCPUBLIC_BLOB, BCRYPT_ECDSA_PUBLIC_P256_MAGIC, public) else { return false };
    unsafe { BCryptVerifySignature(k.0, None, &sha256(message), signature, Default::default()) }.is_ok()
}

/// Creates a key pair: (public: X and Y; private: X, Y and D).
pub fn generate() -> Option<(Vec<u8>, Vec<u8>)> {
    unsafe {
        let mut h = BCRYPT_KEY_HANDLE::default();
        BCryptGenerateKeyPair(ALG, &mut h, 256, 0).ok().ok()?;
        let k = Key(h);
        BCryptFinalizeKeyPair(k.0, 0).ok().ok()?;
        let mut blob = [0u8; 8 + 96];
        let mut n = 0;
        BCryptExportKey(k.0, None, BCRYPT_ECCPRIVATE_BLOB, Some(&mut blob), &mut n, 0).ok().ok()?;
        (n as usize == blob.len()).then(|| (blob[8..72].to_vec(), blob[8..].to_vec()))
    }
}

pub fn sign(private: &[u8], message: &[u8]) -> Option<Vec<u8>> {
    if private.len() != 96 {
        return None;
    }
    let k = import(BCRYPT_ECCPRIVATE_BLOB, BCRYPT_ECDSA_PRIVATE_P256_MAGIC, private)?;
    let mut out = [0u8; 64];
    let mut n = 0;
    unsafe { BCryptSignHash(k.0, None, &sha256(message), Some(&mut out), &mut n, Default::default()) }.ok().ok()?;
    (n == 64).then(|| out.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_hashes() {
        assert_eq!(hex(&sha256(b"abc")), "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD");
        assert_eq!(hex(&sha256(b"")), "E3B0C44298FC1C149AFBF4C8996FB92427AE41E4649B934CA495991B7852B855");
    }

    #[test]
    fn signatures() {
        let (public, private) = generate().unwrap();
        let sig = sign(&private, b"sums").unwrap();
        assert!(verify(&public, b"sums", &sig));
        assert!(!verify(&public, b"Sums", &sig));
        let mut bad = sig.clone();
        bad[10] ^= 1;
        assert!(!verify(&public, b"sums", &bad));
        let (other, _) = generate().unwrap();
        assert!(!verify(&other, b"sums", &sig));
        assert!(!verify(&public[..63], b"sums", &sig));
        assert!(!verify(&[0; 64], b"sums", &sig));
    }

    /// RFC 6979, appendix A.2.5 (P-256, SHA-256, message "sample"): proves that the format is the standard one.
    #[test]
    fn standard_vector() {
        let public = unhex(concat!(
            "60FED4BA255A9D31C961EB74C6356D68C049B8923B61FA6CE669622E60F29FB6",
            "7903FE1008B8BC99A41AE9E95628BC64F2F1B20C2D7E9F5177A3C294D4462299"
        ))
        .unwrap();
        let sig = unhex(concat!(
            "EFD48B2AACB6A8FD1140DD9CD45E81D69D2C877B56AAF991C34D0EA84EAF3716",
            "F7CB1C942D657C41D436C7A1B6E29F65F3E900DBB9AFF4064DC4AB2F843ACDA8"
        ))
        .unwrap();
        assert!(verify(&public, b"sample", &sig));
        assert!(!verify(&public, b"test", &sig));
    }

    #[test]
    fn hex_text() {
        assert_eq!(unhex("0aFF"), Some(vec![10, 255]));
        assert_eq!(unhex("0a F"), None);
        assert_eq!(unhex("é1"), None);
    }
}

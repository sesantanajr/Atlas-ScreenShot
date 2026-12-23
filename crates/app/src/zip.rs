//! Just enough of the ZIP format to take one file out of a package that was already verified.

use std::io::{Read, Seek, SeekFrom};

fn u16_at(b: &[u8], i: usize) -> Option<usize> {
    b.get(i..i + 2).map(|x| u16::from_le_bytes(x.try_into().unwrap()) as usize)
}

fn u32_at(b: &[u8], i: usize) -> Option<usize> {
    b.get(i..i + 4).map(|x| u32::from_le_bytes(x.try_into().unwrap()) as usize)
}

/// Contents of the file with this exact name, at the root of the package.
pub fn read_file<R: Read + Seek>(mut zip: R, name: &str, limit: usize) -> Result<Vec<u8>, String> {
    let bad = || String::from("the package is damaged");
    let io = |e: std::io::Error| e.to_string();
    // The directory of the package is at the end, before a comment of up to 64 KB.
    let len = zip.seek(SeekFrom::End(0)).map_err(io)?;
    let tail = len.min(22 + 65_535);
    zip.seek(SeekFrom::Start(len - tail)).map_err(io)?;
    let mut end = vec![0; tail as usize];
    zip.read_exact(&mut end).map_err(io)?;
    let at = end.windows(4).rposition(|w| w == b"PK\x05\x06").ok_or_else(bad)?;
    let (size, start) = (u32_at(&end, at + 12).ok_or_else(bad)?, u32_at(&end, at + 16).ok_or_else(bad)?);
    if (start + size) as u64 > len {
        return Err(bad());
    }
    let mut dir = vec![0; size];
    zip.seek(SeekFrom::Start(start as u64)).map_err(io)?;
    zip.read_exact(&mut dir).map_err(io)?;
    let mut i = 0;
    while dir.get(i..i + 4) == Some(b"PK\x01\x02") {
        let field = |o: usize| u32_at(&dir, i + o).ok_or_else(bad);
        let n = |o: usize| u16_at(&dir, i + o).ok_or_else(bad);
        let (method, crc, packed, full, local) = (n(10)?, field(16)?, field(20)?, field(24)?, field(42)?);
        let (name_len, extra, comment) = (n(28)?, n(30)?, n(32)?);
        if dir.get(i + 46..i + 46 + name_len) == Some(name.as_bytes()) {
            if full > limit || packed > limit {
                return Err(bad());
            }
            // The local header repeats the name, and its extra field may have another size.
            let mut head = [0; 30];
            zip.seek(SeekFrom::Start(local as u64)).map_err(io)?;
            zip.read_exact(&mut head).map_err(io)?;
            if &head[..4] != b"PK\x03\x04" {
                return Err(bad());
            }
            let skip = u16_at(&head, 26).unwrap() + u16_at(&head, 28).unwrap();
            zip.seek(SeekFrom::Current(skip as i64)).map_err(io)?;
            let mut data = vec![0; packed];
            zip.read_exact(&mut data).map_err(io)?;
            let out = match method {
                0 => data,
                8 => miniz_oxide::inflate::decompress_to_vec_with_limit(&data, full).map_err(|_| bad())?,
                _ => return Err(bad()),
            };
            return if out.len() == full && crc32(&out) as usize == crc { Ok(out) } else { Err(bad()) };
        }
        i += 46 + name_len + extra + comment;
    }
    Err(format!("{name} is not in the package"))
}

pub fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (i, t) in table.iter_mut().enumerate() {
        *t = (0..8).fold(i as u32, |c, _| if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 });
    }
    !data.iter().fold(!0u32, |c, b| table[((c ^ *b as u32) & 0xFF) as usize] ^ (c >> 8))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Small package writer, for the tests of the updater as well.
    pub fn pack(files: &[(&str, &[u8])], deflate: bool) -> Vec<u8> {
        let (mut out, mut dir) = (Vec::new(), Vec::new());
        for (name, data) in files {
            let body = if deflate { miniz_oxide::deflate::compress_to_vec(data, 6) } else { data.to_vec() };
            let at = out.len() as u32;
            let mut common = Vec::new();
            common.extend_from_slice(&[20, 0, 0, 0, if deflate { 8 } else { 0 }, 0, 0, 0, 0, 0]);
            common.extend_from_slice(&crc32(data).to_le_bytes());
            common.extend_from_slice(&(body.len() as u32).to_le_bytes());
            common.extend_from_slice(&(data.len() as u32).to_le_bytes());
            common.extend_from_slice(&(name.len() as u16).to_le_bytes());
            out.extend_from_slice(b"PK\x03\x04");
            out.extend_from_slice(&common);
            // An extra field that only exists here.
            out.extend_from_slice(&[4, 0]);
            out.extend_from_slice(name.as_bytes());
            out.extend_from_slice(&[1, 2, 0, 0]);
            out.extend_from_slice(&body);
            dir.extend_from_slice(b"PK\x01\x02\x14\x00");
            dir.extend_from_slice(&common);
            dir.extend_from_slice(&[0; 12]);
            dir.extend_from_slice(&at.to_le_bytes());
            dir.extend_from_slice(name.as_bytes());
        }
        let start = out.len() as u32;
        out.extend_from_slice(&dir);
        out.extend_from_slice(b"PK\x05\x06\0\0\0\0");
        out.extend_from_slice(&[files.len() as u8, 0, files.len() as u8, 0]);
        out.extend_from_slice(&(dir.len() as u32).to_le_bytes());
        out.extend_from_slice(&start.to_le_bytes());
        out.extend_from_slice(&[3, 0, b'o', b'i', b'!']);
        out
    }

    #[test]
    fn takes_a_file_out() {
        let big: Vec<u8> = (0..200_000u32).map(|i| (i.wrapping_mul(i) >> 7) as u8).collect();
        for deflate in [false, true] {
            let z = pack(&[("README.md", b"oi"), ("AtlasScreenShot.exe", &big), ("x/AtlasScreenShot.exe", b"no")], deflate);
            let read = |n: &str, limit| read_file(std::io::Cursor::new(&z), n, limit);
            assert_eq!(read("AtlasScreenShot.exe", 1 << 20).unwrap(), big);
            assert_eq!(read("README.md", 1 << 20).unwrap(), b"oi");
            assert!(read("other", 1 << 20).is_err());
            assert!(read("AtlasScreenShot.exe", 1000).is_err(), "larger than allowed");
        }
    }

    #[test]
    fn damaged_packages_are_refused() {
        let mut z = pack(&[("a", b"some contents that matter")], false);
        let i = z.windows(4).position(|w| w == b"some").unwrap();
        z[i] ^= 1;
        assert!(read_file(std::io::Cursor::new(&z), "a", 1000).is_err());
        for n in 0..z.len() {
            let _ = read_file(std::io::Cursor::new(&z[..n]), "a", 1000);
        }
        assert!(read_file(std::io::Cursor::new(b"not a package"), "a", 1000).is_err());
    }
}

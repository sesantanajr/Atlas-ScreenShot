//! Just enough of the ZIP format to take one file out of a package that was already verified, and to make the packages of
//! the releases.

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

/// Package with these files. The same files always give the same bytes: the dates inside are fixed.
pub fn pack(files: &[(&str, &[u8])]) -> Vec<u8> {
    const DATE: u32 = (2026 - 1980) << 25 | 1 << 21 | 1 << 16;
    let (mut body, mut index) = (Vec::new(), Vec::new());
    for (name, data) in files {
        let packed = miniz_oxide::deflate::compress_to_vec(data, 9);
        let mut common = Vec::new();
        for v in [20u16, 0x0800, 8] {
            common.extend(v.to_le_bytes());
        }
        for v in [DATE, crc32(data), packed.len() as u32, data.len() as u32] {
            common.extend(v.to_le_bytes());
        }
        common.extend((name.len() as u16).to_le_bytes());
        common.extend([0, 0]);
        let at = body.len() as u32;
        body.extend(b"PK\x03\x04");
        body.extend(&common);
        body.extend(name.as_bytes());
        body.extend(&packed);
        index.extend(b"PK\x01\x02\x14\x00");
        index.extend(&common);
        index.extend([0; 10]);
        index.extend(at.to_le_bytes());
        index.extend(name.as_bytes());
    }
    let (at, len, n) = (body.len() as u32, index.len() as u32, files.len() as u16);
    body.extend(index);
    body.extend(b"PK\x05\x06");
    for v in [0, 0, n, n] {
        body.extend(v.to_le_bytes());
    }
    body.extend(len.to_le_bytes());
    body.extend(at.to_le_bytes());
    body.extend([0, 0]);
    body
}

fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (i, t) in table.iter_mut().enumerate() {
        *t = (0..8).fold(i as u32, |c, _| if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 });
    }
    !data.iter().fold(!0u32, |c, b| table[((c ^ *b as u32) & 0xFF) as usize] ^ (c >> 8))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Writer with what other programs do and the one above does not.
    fn odd_package(files: &[(&str, &[u8])], deflate: bool) -> Vec<u8> {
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
            let z = odd_package(
                &[("README.md", b"oi"), ("AtlasScreenShot.exe", &big), ("x/AtlasScreenShot.exe", b"no")],
                deflate,
            );
            let read = |n: &str, limit| read_file(std::io::Cursor::new(&z), n, limit);
            assert_eq!(read("AtlasScreenShot.exe", 1 << 20).unwrap(), big);
            assert_eq!(read("README.md", 1 << 20).unwrap(), b"oi");
            assert!(read("other", 1 << 20).is_err());
            assert!(read("AtlasScreenShot.exe", 1000).is_err(), "larger than allowed");
        }
    }

    #[test]
    fn reads_what_it_writes() {
        let text = "açaí ".repeat(500);
        let z = pack(&[("a.txt", b""), ("b.txt", text.as_bytes())]);
        assert!(z.len() < 400, "{}", z.len());
        assert_eq!(read_file(std::io::Cursor::new(&z), "b.txt", 10_000).unwrap(), text.as_bytes());
        assert_eq!(read_file(std::io::Cursor::new(&z), "a.txt", 10_000).unwrap(), b"");
    }

    #[test]
    fn damaged_packages_are_refused() {
        let mut z = odd_package(&[("a", b"some contents that matter")], false);
        let i = z.windows(4).position(|w| w == b"some").unwrap();
        z[i] ^= 1;
        assert!(read_file(std::io::Cursor::new(&z), "a", 1000).is_err());
        for n in 0..z.len() {
            let _ = read_file(std::io::Cursor::new(&z[..n]), "a", 1000);
        }
        assert!(read_file(std::io::Cursor::new(b"not a package"), "a", 1000).is_err());
    }
}

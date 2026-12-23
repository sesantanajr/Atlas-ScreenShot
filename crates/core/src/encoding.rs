//! Text files that other programs wrote.

use windows::Win32::Globalization::{CP_ACP, MultiByteToWideChar};

/// What a text file says. The PowerShell of Windows writes in UTF-16, in UTF-8 with a byte order mark or, like old
/// editors, in the encoding of the computer. 1.x understood the first two.
pub fn text(bytes: &[u8]) -> String {
    let utf16 = |bytes: &[u8], order: fn([u8; 2]) -> u16| {
        let units: Vec<u16> = bytes.as_chunks().0.iter().copied().map(order).collect();
        String::from_utf16_lossy(&units)
    };
    match bytes {
        [0xFF, 0xFE, rest @ ..] => utf16(rest, u16::from_le_bytes),
        [0xFE, 0xFF, rest @ ..] => utf16(rest, u16::from_be_bytes),
        [0xEF, 0xBB, 0xBF, rest @ ..] | rest => {
            std::str::from_utf8(rest).map_or_else(|_| of_the_computer(rest), str::to_owned)
        }
    }
}

fn of_the_computer(bytes: &[u8]) -> String {
    // No encoding of Windows needs more units than bytes.
    let mut units = vec![0u16; bytes.len()];
    let n = unsafe { MultiByteToWideChar(CP_ACP, Default::default(), bytes, Some(&mut units)) };
    String::from_utf16_lossy(&units[..n.max(0) as usize])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_encodings_of_windows_powershell() {
        let words = "Área de trabalho\r\n";
        let utf16 = |order: fn(u16) -> [u8; 2]| "\u{feff}".encode_utf16().chain(words.encode_utf16()).flat_map(order);
        for (name, bytes) in [
            ("UTF-8", words.into()),
            ("UTF-8 with a byte order mark", format!("\u{feff}{words}").into_bytes()),
            ("UTF-16", utf16(u16::to_le_bytes).collect()),
            ("UTF-16, big end first", utf16(u16::to_be_bytes).collect()),
        ] {
            assert_eq!(text(&bytes), words, "{name}");
        }
        for nothing in [b"".as_slice(), b"\xFF\xFE", b"\xFF\xFEa", b"\xEF\xBB\xBF"] {
            assert_eq!(text(nothing), "");
        }
        // The one of most of Europe and America. What is not in it does not hide the rest.
        if unsafe { windows::Win32::Globalization::GetACP() } == 1252 {
            assert_eq!(text(b"\xC1rea de trabalho\r\n"), words);
        }
        assert!(text(b"{\"a\": 1, \"b\": \"\xFF\x81\"}").starts_with("{\"a\": 1, \"b\": \""));
    }
}

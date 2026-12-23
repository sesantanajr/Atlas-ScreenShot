//! Tasks of the project: `cargo xtask <task>`.

use std::path::{Path, PathBuf};
use std::process::exit;

use atlas_core::{crypto, update};
use atlas_ui::*;

const HELP: &str = "\
cargo xtask icon                    draws crates/app/assets/app.ico from the logo in the code
cargo xtask zip <out.zip> <file>... packs files, all in the root of the package
cargo xtask sums <folder>           writes SHA256SUMS.txt with every file in the folder
cargo xtask keygen <new-file>       creates the key that signs the releases; the public part goes to the source
cargo xtask sign <SHA256SUMS.txt> [<key-file>]
                                    writes SHA256SUMS.txt.sig (without a file, the key comes from ATLAS_SIGNING_KEY)
cargo xtask verify <SHA256SUMS.txt> checks the signature and the files with the keys in the source";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match args[..] {
        ["icon"] => icon(),
        ["zip", out, ref files @ ..] if !files.is_empty() => pack(Path::new(out), files),
        ["sums", folder] => sums(Path::new(folder)),
        ["keygen", file] => keygen(Path::new(file)),
        ["sign", list] => std::env::var("ATLAS_SIGNING_KEY")
            .map_err(|_| "ATLAS_SIGNING_KEY is not set".to_owned())
            .and_then(|key| sign(Path::new(list), &key)),
        ["sign", list, key] => read(Path::new(key)).and_then(|k| sign(Path::new(list), &String::from_utf8_lossy(&k))),
        ["verify", list] => verify(Path::new(list)),
        _ => {
            eprintln!("{HELP}");
            exit(2);
        }
    };
    match done {
        Ok(s) => println!("{s}"),
        Err(e) => {
            eprintln!("{e}");
            exit(1);
        }
    }
}

type Done = Result<String, String>;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_owned()
}

fn read(p: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()))
}

fn write(p: &Path, b: &[u8]) -> Result<(), String> {
    std::fs::write(p, b).map_err(|e| format!("{}: {e}", p.display()))
}

// ---- Icon ---------------------------------------------------------------------------------------------------------

/// Sizes Windows asks for between 100 % and 400 %.
const SIDES: [u32; 10] = [16, 20, 24, 28, 32, 40, 48, 56, 64, 256];

fn icon() -> Done {
    gfx::init_com();
    let g = Gfx::new(Driver::Software).map_err(|e| e.to_string())?;
    let mut images = Vec::new();
    for side in SIDES {
        let s = side as f32;
        let px = Canvas::new(&g)
            .and_then(|mut c| c.render(side, side, 1.0, Color::TRANSPARENT, |p| atlas_app::brand::paint(p, rect(0.0, 0.0, s, s))))
            .map_err(|e| e.to_string())?;
        // Only the big one is compressed: old tools read nothing else in the small ones.
        images.push(if side == 256 { gfx::encode_png(&px).map_err(|e| e.to_string())? } else { bitmap(&px) });
    }
    let mut out = Vec::new();
    for v in [0u16, 1, SIDES.len() as u16] {
        out.extend(v.to_le_bytes());
    }
    let mut at = 6 + 16 * SIDES.len() as u32;
    for (side, b) in SIDES.iter().zip(&images) {
        out.extend([*side as u8, *side as u8, 0, 0, 1, 0, 32, 0]);
        out.extend((b.len() as u32).to_le_bytes());
        out.extend(at.to_le_bytes());
        at += b.len() as u32;
    }
    out.extend(images.concat());
    let path = root().join("crates/app/assets/app.ico");
    write(&path, &out)?;
    Ok(format!("{} ({} bytes)", path.display(), out.len()))
}

/// Picture of an icon: a bitmap without file header, upside down, with a mask that nobody uses any more.
fn bitmap(px: &Pixels) -> Vec<u8> {
    let data = gfx::unpremultiply(px);
    let row = px.w as usize * 4;
    let mask = (px.w as usize).div_ceil(32) * 4;
    let mut b = Vec::new();
    for v in [40, px.w, px.h * 2, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] {
        b.extend(v.to_le_bytes());
    }
    for y in (0..px.h as usize).rev() {
        b.extend(&data[y * row..(y + 1) * row]);
    }
    for y in (0..px.h as usize).rev() {
        let mut line = vec![0u8; mask];
        for x in 0..px.w as usize {
            if data[y * row + x * 4 + 3] == 0 {
                line[x / 8] |= 0x80 >> (x % 8);
            }
        }
        b.extend(line);
    }
    b
}

// ---- Packages -----------------------------------------------------------------------------------------------------

/// The same files always give the same package: the dates inside are fixed.
fn pack(out: &Path, files: &[&str]) -> Done {
    const DATE: u32 = (2026 - 1980) << 25 | 1 << 21 | 1 << 16;
    let (mut body, mut index) = (Vec::new(), Vec::new());
    for f in files {
        let path = Path::new(f);
        let data = read(path)?;
        let name = path.file_name().ok_or("a folder cannot be packed")?.to_string_lossy().into_owned();
        let packed = miniz_oxide::deflate::compress_to_vec(&data, 10);
        let mut common = Vec::new();
        for v in [20u16, 0x0800, 8] {
            common.extend(v.to_le_bytes());
        }
        for v in [DATE, atlas_app::zip::crc32(&data), packed.len() as u32, data.len() as u32] {
            common.extend(v.to_le_bytes());
        }
        common.extend((name.len() as u16).to_le_bytes());
        common.extend([0, 0]);
        let at = body.len() as u32;
        body.extend(0x0403_4B50u32.to_le_bytes());
        body.extend(&common);
        body.extend(name.as_bytes());
        body.extend(&packed);
        index.extend(0x0201_4B50u32.to_le_bytes());
        index.extend(20u16.to_le_bytes());
        index.extend(&common);
        index.extend([0; 10]);
        index.extend(at.to_le_bytes());
        index.extend(name.as_bytes());
    }
    let (at, len, n) = (body.len() as u32, index.len() as u32, files.len() as u16);
    body.extend(index);
    body.extend(0x0605_4B50u32.to_le_bytes());
    for v in [0, 0, n, n] {
        body.extend(v.to_le_bytes());
    }
    body.extend(len.to_le_bytes());
    body.extend(at.to_le_bytes());
    body.extend([0, 0]);
    write(out, &body)?;
    Ok(format!("{} ({} bytes)", out.display(), body.len()))
}

fn sums(folder: &Path) -> Done {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .map_err(|e| format!("{}: {e}", folder.display()))?
        .flatten()
        .filter(|e| e.path().is_file())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| !n.starts_with("SHA256SUMS"))
        .collect();
    names.sort();
    let mut text = String::new();
    for n in &names {
        text += &format!("{}  {n}\n", crypto::hex(&crypto::sha256(&read(&folder.join(n))?)).to_lowercase());
    }
    write(&folder.join("SHA256SUMS.txt"), text.as_bytes())?;
    Ok(text.trim_end().to_owned())
}

// ---- Signature of the releases ------------------------------------------------------------------------------------

fn keygen(file: &Path) -> Done {
    if file.exists() {
        return Err(format!("{} already exists; a key is never replaced", file.display()));
    }
    let (public, private) = crypto::generate().ok_or("Windows could not create the key")?;
    write(file, format!("{}\n", crypto::hex(&private)).as_bytes())?;
    let list = root().join("crates/core/update-keys.txt");
    let mut text = String::from_utf8_lossy(&read(&list)?).into_owned();
    if !text.ends_with('\n') {
        text.push('\n');
    }
    text += &format!("{}\n", crypto::hex(&public));
    write(&list, text.as_bytes())?;
    Ok(format!(
        "Private key: {}\nKeep it outside the repository, with a copy in a safe place. Its content is the value of the ATLAS_SIGNING_KEY secret.\nPublic key added to {}",
        file.display(),
        list.display()
    ))
}

fn sign(list: &Path, key: &str) -> Done {
    let private = crypto::unhex(key.trim()).ok_or("the key is not valid")?;
    let text = read(list)?;
    let s = crypto::sign(&private, &text).ok_or("the key could not sign")?;
    if !update::trusted_keys().iter().any(|k| crypto::verify(k, &text, &s)) {
        return Err("this key is not in crates/core/update-keys.txt: the installed programs would refuse the release".into());
    }
    let out = PathBuf::from(format!("{}.sig", list.display()));
    write(&out, format!("{}\n", crypto::hex(&s)).as_bytes())?;
    Ok(out.display().to_string())
}

fn verify(list: &Path) -> Done {
    let text = read(list)?;
    let keys = update::trusted_keys();
    let signature = read(Path::new(&format!("{}.sig", list.display()))).ok();
    let signed = match (&signature, keys.is_empty()) {
        (_, true) => "no key in the source: only the hashes were checked",
        (None, _) => return Err("the signature is missing".into()),
        (Some(s), _) => {
            let s = crypto::unhex(String::from_utf8_lossy(s).trim()).ok_or("the signature is not valid")?;
            if !keys.iter().any(|k| crypto::verify(k, &text, &s)) {
                return Err("the signature was not made by a key of this project".into());
            }
            "signature: ok"
        }
    };
    let folder = list.parent().unwrap_or(Path::new("."));
    let text = String::from_utf8_lossy(&text).into_owned();
    let mut n = 0;
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let (hash, name) = line.split_once("  ").ok_or("SHA256SUMS.txt is not valid")?;
        if !crypto::hex(&crypto::sha256(&read(&folder.join(name.trim()))?)).eq_ignore_ascii_case(hash) {
            return Err(format!("{name} does not match its hash"));
        }
        n += 1;
    }
    Ok(format!("{n} files: ok\n{signed}"))
}

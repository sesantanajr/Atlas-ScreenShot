//! Tasks of the project: `cargo xtask <task>`.

use std::path::{Path, PathBuf};
use std::process::exit;

use atlas_core::{crypto, update};
use atlas_ui::*;

const HELP: &str = "\
cargo xtask icon                    draws crates/app/assets/app.ico from the logo in the code
cargo xtask wizard                  draws the picture of the installer, packaging/msi/art.jpg
cargo xtask notices                 writes THIRD-PARTY-NOTICES.md: the licences of what is inside the program
cargo xtask notices --check         fails when that file is out of date
cargo xtask renumber <exe> <out> <version>
                                    the same program with another version, for the tests of the update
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
        ["wizard"] => wizard(),
        ["notices"] => notices(false),
        ["notices", "--check"] => notices(true),
        ["renumber", exe, out, version] => renumber(Path::new(exe), Path::new(out), version),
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
            .and_then(|mut c| {
                c.render(side, side, 1.0, Color::TRANSPARENT, |p| atlas_app::brand::paint(p, rect(0.0, 0.0, s, s)))
            })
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

/// Picture on the left of every page of the installer. Windows Installer stretches it to the scale of the screen, and
/// shrinking looks better than enlarging: it is three times the size that it has at 100 %.
fn wizard() -> Done {
    const W: f32 = 136.0;
    const H: f32 = 280.0;
    const TIMES: f32 = 4.0;
    gfx::init_com();
    let g = Gfx::new(Driver::Software).map_err(|e| e.to_string())?;
    let px = Canvas::new(&g)
        .and_then(|mut c| {
            c.render((W * TIMES) as u32, (H * TIMES) as u32, TIMES, Color::WHITE, |p| art(p, rect(0.0, 0.0, W, H)))
        })
        .map_err(|e| e.to_string())?;
    let path = root().join("packaging/msi/art.jpg");
    let bytes = gfx::encode_jpeg(&px, 92).map_err(|e| e.to_string())?;
    write(&path, &bytes)?;
    Ok(format!("{} ({} bytes)", path.display(), bytes.len()))
}

/// The logo inside a selection, as when an area of the screen is being captured.
fn art(p: &mut Painter, all: Rect) {
    let white = |a: f32| Color::rgba(0xFFFFFF, a);
    let stops = vec![(0.0, Color::rgb(0x0E1015)), (0.55, Color::rgb(0x1A2050)), (1.0, Color::rgb(0x2B2A6E))];
    p.fill_rect(all, Fill::Linear(pt(0.0, 0.0), pt(0.7, 1.0), stops));
    let glow = vec![(0.0, Color::rgba(0x4F6BF6, 0.5)), (1.0, Color::rgba(0x4F6BF6, 0.0))];
    p.fill_rect(all, Fill::Radial(pt(0.5, 0.36), 0.8, glow));

    let area = rect(26.0, 58.0, 84.0, 84.0);
    for y in [area.y, area.bottom()] {
        p.fill_rect(rect(0.0, y - 0.25, all.w, 0.5), white(0.08));
    }
    for x in [area.x, area.right()] {
        p.fill_rect(rect(x - 0.25, 0.0, 0.5, all.h), white(0.08));
    }
    p.fill_rect(area, white(0.04));
    p.stroke_round(area, 0.0, 0.75, white(0.55));
    for x in [area.x, area.x + area.w / 2.0, area.right()] {
        for y in [area.y, area.y + area.h / 2.0, area.bottom()] {
            if (x, y) != (area.x + area.w / 2.0, area.y + area.h / 2.0) {
                p.fill_ellipse(rect(x - 1.75, y - 1.75, 3.5, 3.5), Color::WHITE);
            }
        }
    }
    atlas_app::brand::paint(p, rect(42.0, 74.0, 52.0, 52.0));

    let mut line = |s: &str, size: f32, weight: u16, y: f32, c: Color| {
        let style = TextStyle { align: Align::Center, face: Face::Display, ..TextStyle::new(size, weight) };
        p.text(s, &style, rect(0.0, y, all.w, size * 1.6), c);
    };
    line("Atlas ScreenShot", 12.0, 600, 158.0, Color::WHITE);
    line("Jornada 365", 8.0, 400, 254.0, white(0.55));
}

// ---- Tests of the update --------------------------------------------------------------------------------------------

/// Changes every text with the version of the program. The new one has to have the same length.
fn renumber(exe: &Path, out: &Path, version: &str) -> Done {
    const NOW: &str = atlas_app::model::VERSION;
    if version.len() != NOW.len() {
        return Err(format!("{version} does not have the length of {NOW}"));
    }
    let wide = |s: &str| s.encode_utf16().flat_map(u16::to_le_bytes).collect::<Vec<u8>>();
    let mut b = read(exe)?;
    let mut n = 0;
    for (from, to) in [(NOW.as_bytes().to_vec(), version.as_bytes().to_vec()), (wide(NOW), wide(version))] {
        let mut i = 0;
        while i + from.len() <= b.len() {
            if b[i..].starts_with(&from) {
                b[i..i + from.len()].copy_from_slice(&to);
                n += 1;
            }
            i += 1;
        }
    }
    // Windows Installer compares the version in numbers, not the texts.
    let number = |s: &str| s.split('.').map(|p| p.parse().unwrap_or(0)).collect::<Vec<u32>>();
    let [major, minor, patch] = number(version)[..] else {
        return Err(format!("{version} is not a version"));
    };
    const FIXED_INFO: [u8; 4] = 0xFEEF_04BD_u32.to_le_bytes();
    let at = b.windows(4).position(|w| w == FIXED_INFO).ok_or("the program has no version in numbers")?;
    for place in [at + 8, at + 16] {
        b[place..place + 4].copy_from_slice(&(major << 16 | minor).to_le_bytes());
        b[place + 4..place + 8].copy_from_slice(&(patch << 16).to_le_bytes());
    }
    write(out, &b)?;
    Ok(format!("{} is {version} in {n} places", out.display()))
}

// ---- Licences -----------------------------------------------------------------------------------------------------

const NOTICES_START: &str = "\
# Código de terceiros / Third-party code

O Atlas ScreenShot é distribuído sob a licença MIT ([LICENSE](LICENSE)). O programa contém o código e os ícones abaixo,
cada um com a sua licença. Arquivo gerado por `cargo xtask notices`; não edite à mão.

Atlas ScreenShot is distributed under the MIT licence. The program contains the code and the icons below, each under its
own licence. Generated by `cargo xtask notices`; do not edit by hand.
";

const RUST_LICENCE: &str = include_str!("../../tools/licences/rust.txt");
const ICONS_LICENCE: &str = include_str!("../../tools/licences/lucide.txt");

/// Licences of the packages that end up inside the program, with equal texts together.
fn notices(check: bool) -> Done {
    use std::collections::{BTreeMap, HashSet};
    let out = std::process::Command::new(std::env::var_os("CARGO").unwrap_or("cargo".into()))
        .args(["metadata", "--format-version", "1", "--locked", "--filter-platform", "x86_64-pc-windows-msvc"])
        .current_dir(root())
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned());
    }
    let m: serde_json::Value = serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?;
    let list = |v: &serde_json::Value| v.as_array().cloned().unwrap_or_default();
    let text = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_owned();
    let packages: BTreeMap<String, serde_json::Value> =
        list(&m["packages"]).into_iter().map(|p| (text(&p["id"]), p)).collect();
    let nodes: BTreeMap<String, Vec<serde_json::Value>> =
        list(&m["resolve"]["nodes"]).into_iter().map(|n| (text(&n["id"]), list(&n["deps"]))).collect();

    // From the program, through what it is linked with. Procedural macros only run while it is compiled.
    let start = packages.values().find(|p| p["name"] == "atlas-screenshot").map(|p| text(&p["id"]));
    let mut todo = vec![start.ok_or("the program is not in the workspace")?];
    let mut seen: HashSet<String> = HashSet::new();
    while let Some(id) = todo.pop() {
        let macros = list(&packages[&id]["targets"]).iter().any(|t| list(&t["kind"]).iter().any(|k| k == "proc-macro"));
        if macros || !seen.insert(id.clone()) {
            continue;
        }
        let linked = nodes[&id].iter().filter(|d| list(&d["dep_kinds"]).iter().any(|k| k["kind"].is_null()));
        todo.extend(linked.map(|d| text(&d["pkg"])));
    }

    let mut by_text: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut add = |name: String, licence: &str| {
        let t = licence.replace('\r', "");
        let t: Vec<&str> = t.lines().map(str::trim_end).collect();
        by_text.entry(t.join("\n").trim_matches('\n').to_owned()).or_default().push(name);
    };
    add("Rust (biblioteca padrão / standard library)".into(), RUST_LICENCE);
    add("Lucide (ícones / icons)".into(), ICONS_LICENCE);
    for p in seen.iter().map(|id| &packages[id]).filter(|p| !p["source"].is_null()) {
        let (name, terms) = (format!("{} {}", text(&p["name"]), text(&p["version"])), text(&p["license"]));
        let manifest = PathBuf::from(text(&p["manifest_path"]));
        let mut files: Vec<PathBuf> = std::fs::read_dir(manifest.parent().unwrap())
            .map_err(|e| e.to_string())?
            .flatten()
            .map(|e| e.path())
            .filter(|f| {
                let n = f.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
                n.starts_with("licen") || n.starts_with("notice")
            })
            .collect();
        files.sort();
        let is = |f: &PathBuf, what: &str| f.to_string_lossy().to_lowercase().ends_with(what);
        // With a choice, the MIT licence. Where several apply at once, all of them but the alternative to MIT.
        if files.iter().any(|f| is(f, "-mit") || is(f, "-mit.md")) {
            let all = terms.contains(" AND ");
            files.retain(|f| is(f, "-mit") || is(f, "-mit.md") || is(f, "notice") || (all && !is(f, "-apache")));
        }
        if files.is_empty() {
            return Err(format!("{name} ({terms}) has no licence file"));
        }
        for f in files {
            add(name.clone(), &String::from_utf8_lossy(&read(&f)?));
        }
    }

    let mut groups: Vec<(Vec<String>, String)> = by_text
        .into_iter()
        .map(|(t, mut names)| {
            names.sort();
            (names, t)
        })
        .collect();
    groups.sort();
    let mut s = NOTICES_START.to_owned();
    for (names, licence) in groups {
        s += &format!("\n## {}\n\n```text\n{licence}\n```\n", names.join(", "));
    }
    let path = root().join("THIRD-PARTY-NOTICES.md");
    if check {
        let now = String::from_utf8_lossy(&read(&path)?).replace('\r', "");
        return if now == s {
            Ok("THIRD-PARTY-NOTICES.md is up to date".into())
        } else {
            Err("THIRD-PARTY-NOTICES.md is out of date: run cargo xtask notices".into())
        };
    }
    write(&path, s.as_bytes())?;
    Ok(format!("{}: {} packages", path.display(), seen.len() - 3))
}

// ---- Packages -----------------------------------------------------------------------------------------------------

fn pack(out: &Path, files: &[&str]) -> Done {
    let mut list = Vec::new();
    for f in files {
        let name = Path::new(f).file_name().ok_or("a folder cannot be packed")?.to_string_lossy().into_owned();
        list.push((name, read(Path::new(f))?));
    }
    let list: Vec<(&str, &[u8])> = list.iter().map(|(n, d)| (n.as_str(), d.as_slice())).collect();
    let z = atlas_app::zip::pack(&list);
    write(out, &z)?;
    Ok(format!("{} ({} bytes)", out.display(), z.len()))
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
        return Err(
            "this key is not in crates/core/update-keys.txt: the installed programs would refuse the release".into()
        );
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

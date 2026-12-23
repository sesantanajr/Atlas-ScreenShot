//! Text and codes in a picture. Everything runs on this computer.

use atlas_ui::*;
use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::DataWriter;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// Windows has no text recognition for the languages of this person.
    Unavailable,
    Nothing,
}

fn engine() -> Option<OcrEngine> {
    if let Ok(e) = OcrEngine::TryCreateFromUserProfileLanguages() {
        return Some(e);
    }
    let langs = OcrEngine::AvailableRecognizerLanguages().ok()?;
    (0..langs.Size().ok()?).find_map(|i| OcrEngine::TryCreateFromLanguage(&langs.GetAt(i).ok()?).ok())
}

/// Reads the text of a picture, one line per line. Call it outside the interface thread.
pub fn text(px: &Pixels) -> Result<String, Failure> {
    let engine = engine().ok_or(Failure::Unavailable)?;
    let limit = OcrEngine::MaxImageDimension().unwrap_or(2600).max(64) as f32;
    // The recognizer was trained with bigger letters than the ones of a 100% screen: enlarging small captures makes it
    // miss far less. Pictures beyond its limit are reduced instead of failing.
    let side = px.w.max(px.h) as f32;
    let k: f32 = if side < 1100.0 {
        2.5
    } else if side < 1900.0 {
        1.6
    } else {
        1.0
    };
    let k = k.min(limit / side.max(1.0));
    // Tiny crops need a margin around the letters.
    let framed = with_margin(px, 12);
    let px = if (k - 1.0).abs() > 0.02 {
        let (w, h) = ((framed.w as f32 * k).min(limit), (framed.h as f32 * k).min(limit));
        gfx::resize(&framed, w as u32, h as u32).unwrap_or(framed)
    } else {
        framed
    };
    let run = || -> windows::core::Result<String> {
        let writer = DataWriter::new()?;
        writer.WriteBytes(&px.data)?;
        let bmp = SoftwareBitmap::CreateCopyFromBuffer(
            &writer.DetachBuffer()?,
            BitmapPixelFormat::Bgra8,
            px.w as i32,
            px.h as i32,
        )?;
        let result = engine.RecognizeAsync(&bmp)?.join()?;
        let lines = result.Lines()?;
        let mut out = Vec::new();
        for i in 0..lines.Size()? {
            out.push(lines.GetAt(i)?.Text()?.to_string_lossy());
        }
        Ok(out.join("\n").trim().to_owned())
    };
    match run() {
        Ok(s) if !s.is_empty() => Ok(s),
        Ok(_) => Err(Failure::Nothing),
        Err(e) => {
            atlas_core::log::write("ocr", &format!("failed: {e}"));
            Err(Failure::Nothing)
        }
    }
}

/// Same picture with a border of the color of its first pixel.
fn with_margin(px: &Pixels, m: u32) -> Pixels {
    if px.w == 0 || px.h == 0 {
        return px.clone();
    }
    let mut out = Pixels::new(px.w + 2 * m, px.h + 2 * m);
    let first: [u8; 4] = px.data[..4].try_into().unwrap();
    out.data.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p.copy_from_slice(&[first[0], first[1], first[2], 255]));
    let stride = out.stride();
    for (y, row) in px.data.chunks_exact(px.stride()).enumerate() {
        let at = (y + m as usize) * stride + m as usize * 4;
        out.data[at..at + row.len()].copy_from_slice(row);
    }
    out
}

/// Contents of every QR code and barcode, without repetition.
pub fn codes(px: &Pixels) -> Vec<String> {
    if px.w < 8 || px.h < 8 {
        return Vec::new();
    }
    let mut found = decode(px);
    if found.is_empty() {
        // Very small or very large codes: try again at another size.
        let k = if px.w.max(px.h) < 1400 { 3.0 } else { 0.5 };
        let other = gfx::resize(px, (px.w as f32 * k) as u32, (px.h as f32 * k) as u32);
        found = other.map(|p| decode(&p)).unwrap_or_default();
    }
    let mut seen = std::collections::HashSet::new();
    found.retain(|s| !s.trim().is_empty() && seen.insert(s.clone()));
    found
}

fn decode(px: &Pixels) -> Vec<String> {
    use rxing::{Luma8LuminanceSource, LuminanceSource};
    // A quiet zone is part of the code: a tight selection would cut it.
    let framed = with_margin(px, 16);
    let luma: Vec<u8> = framed
        .data
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| {
            let k = 255 - p[3] as u32;
            ((p[2] as u32 * 299 + p[1] as u32 * 587 + p[0] as u32 * 114) / 1000 + k).min(255) as u8
        })
        .collect();
    let (w, h) = (framed.w as usize, framed.h as usize);
    // The library may panic with noise that looks like a code.
    let run = std::panic::catch_unwind(move || {
        let Ok(source) = Luma8LuminanceSource::new(luma, framed.w, framed.h) else { return Vec::new() };
        let mut found = scan(source.clone());
        found.retain(|f| {
            // Short barcodes appear by chance in one line of a noisy picture. A real one is as tall as its bars, so it
            // is still there without that line.
            let Some((a, b)) = f.line else { return true };
            let without =
                |at: f32, len: usize, crop: &dyn Fn(usize, usize) -> rxing::common::Result<Luma8LuminanceSource>| {
                    let (before, after) = ((at as usize).saturating_sub(2), at as usize + 3);
                    [(0, before), (after, len.saturating_sub(after))]
                        .into_iter()
                        .filter(|p| p.1 >= 3)
                        .any(|(from, n)| crop(from, n).is_ok_and(|c| scan(c).iter().any(|o| o.text == f.text)))
                };
            if (a.1 - b.1).abs() <= (a.0 - b.0).abs() {
                without(a.1, h, &|y, n| source.crop(0, y, w, n))
            } else {
                without(a.0, w, &|x, n| source.crop(x, 0, n, h))
            }
        });
        found.into_iter().map(|f| f.text).collect()
    });
    run.unwrap_or_default()
}

struct Code {
    text: String,
    /// Ends of the line where a kind of barcode with little redundancy was read.
    line: Option<((f32, f32), (f32, f32))>,
}

fn scan(source: rxing::Luma8LuminanceSource) -> Vec<Code> {
    use rxing::common::HybridBinarizer;
    use rxing::multi::{GenericMultipleBarcodeReader, MultipleBarcodeReader};
    use rxing::{BarcodeFormat as F, BinaryBitmap, DecodeHints, MultiFormatReader, RXingResult, Reader};
    let entry = |r: &RXingResult| {
        let strong = matches!(
            r.getBarcodeFormat(),
            F::QR_CODE
                | F::MICRO_QR_CODE
                | F::RECTANGULAR_MICRO_QR_CODE
                | F::DATA_MATRIX
                | F::AZTEC
                | F::PDF_417
                | F::MAXICODE
        );
        let p = r.getPoints();
        let ends = p.first().zip(p.last()).map(|(a, b)| ((a.x, a.y), (b.x, b.y)));
        Code { text: r.getText().to_owned(), line: if strong { None } else { ends } }
    };
    let hints = DecodeHints { TryHarder: Some(true), AlsoInverted: Some(true), ..Default::default() };
    let mut bmp = BinaryBitmap::new(HybridBinarizer::new(source.clone()));
    let mut all = GenericMultipleBarcodeReader::new(MultiFormatReader::default());
    if let Ok(list) = all.decode_multiple_with_hints(&mut bmp, &hints)
        && !list.is_empty()
    {
        return list.iter().map(entry).collect();
    }
    let mut bmp = BinaryBitmap::new(HybridBinarizer::new(source));
    MultiFormatReader::default().decode_with_hints(&mut bmp, &hints).iter().map(entry).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn qr(s: &str, module: u32) -> Pixels {
        use rxing::Writer;
        let m = rxing::MultiFormatWriter.encode(s, &rxing::BarcodeFormat::QR_CODE, 1, 1).unwrap();
        let (w, h) = (m.getWidth(), m.getHeight());
        let mut px = Pixels::new(w * module, h * module);
        for (i, p) in px.data.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let (x, y) = (i as u32 % (w * module), i as u32 / (w * module));
            let v = if m.get(x / module, y / module) { 0 } else { 255 };
            p.copy_from_slice(&[v, v, v, 255]);
        }
        px
    }

    fn place(on: &mut Pixels, px: &Pixels, x: u32, y: u32) {
        let stride = on.stride();
        for (i, row) in px.data.chunks_exact(px.stride()).enumerate() {
            let at = (y as usize + i) * stride + x as usize * 4;
            on.data[at..at + row.len()].copy_from_slice(row);
        }
    }

    #[test]
    fn reads_one_and_many_codes() {
        gfx::init_com();
        assert_eq!(codes(&qr("https://jornada365.cloud", 4)), ["https://jornada365.cloud"]);
        let (a, b) = (qr("primeiro", 5), qr("segundo", 5));
        let mut sheet = Pixels::new(900, 500);
        sheet.data.fill(255);
        place(&mut sheet, &a, 40, 60);
        place(&mut sheet, &b, 500, 200);
        let mut all = codes(&sheet);
        all.sort();
        assert_eq!(all, ["primeiro", "segundo"]);
    }

    #[test]
    fn reads_barcodes_in_both_directions() {
        use rxing::Writer;
        gfx::init_com();
        let m = rxing::MultiFormatWriter.encode("7891000315507", &rxing::BarcodeFormat::EAN_13, 200, 40).unwrap();
        let (w, h) = (m.getWidth(), m.getHeight());
        let draw = |w: u32, h: u32, on: &dyn Fn(u32, u32) -> bool| {
            let mut px = Pixels::new(w, h);
            for (i, p) in px.data.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let v = if on(i as u32 % w, i as u32 / w) { 0 } else { 255 };
                p.copy_from_slice(&[v, v, v, 255]);
            }
            px
        };
        assert_eq!(codes(&draw(w, h, &|x, y| m.get(x, y))), ["7891000315507"]);
        assert_eq!(codes(&draw(h, w, &|x, y| m.get(y, x))), ["7891000315507"]);
    }

    #[test]
    fn reads_small_and_inverted_codes() {
        gfx::init_com();
        assert_eq!(codes(&qr("pequeno", 1)), ["pequeno"]);
        let mut px = qr("invertido", 4);
        px.data.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p[..3].iter_mut().for_each(|c| *c = 255 - *c));
        assert_eq!(codes(&px), ["invertido"]);
    }

    #[test]
    fn noise_is_not_a_code() {
        gfx::init_com();
        let mut px = Pixels::new(300, 200);
        let mut s = 7u32;
        for p in px.data.as_chunks_mut::<4>().0 {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let v = (s >> 24) as u8;
            p.copy_from_slice(&[v, v, v, 255]);
        }
        assert!(codes(&px).is_empty());
        assert!(codes(&Pixels::new(4, 4)).is_empty());
    }

    #[test]
    fn reads_text_when_windows_can() {
        gfx::init_com();
        if engine().is_none() {
            eprintln!("no recognizer installed: skipped");
            return;
        }
        let g = Gfx::new(Driver::Software).unwrap();
        let px = Canvas::new(&g)
            .unwrap()
            .render(420, 80, 1.0, Color::WHITE, |p| {
                p.text("Atlas ScreenShot 2026", &TextStyle::new(14.0, 400), rect(20.0, 20.0, 380.0, 40.0), Color::BLACK)
            })
            .unwrap();
        let s = text(&px).unwrap();
        assert!(s.contains("Atlas") && s.contains("2026"), "{s}");
        let blank = Canvas::new(&g).unwrap().render(200, 80, 1.0, Color::WHITE, |_| {}).unwrap();
        assert_eq!(text(&blank), Err(Failure::Nothing));
    }
}

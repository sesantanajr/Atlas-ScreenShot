//! Work that would freeze the interface: compressing, copying and saving captures, reading text and codes.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use atlas_core::log;
use atlas_core::settings::{Mode, Settings};
use atlas_ui::{Image, Pixels, gfx};
use windows::Win32::Foundation::HWND;

use crate::instance::{Mailbox, Note};
use crate::session::{self, Kept};
use crate::{output, overlay, reader, updater};

/// Finished work, on its way back to the interface.
pub enum Done {
    Picture(Box<Picture>),
    Read {
        window: u64,
        found: overlay::Found,
    },
    Update(updater::Step),
    /// Captures of the version that was replaced.
    Restored(Vec<(Kept, Pixels)>),
}

impl std::fmt::Debug for Done {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Done::Picture(_) => "Picture",
            Done::Read { .. } => "Read",
            Done::Update(_) => "Update",
            Done::Restored(_) => "Restored",
        })
    }
}

/// Where the result of a picture is announced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reply {
    /// Card in the corner of the screen.
    Card,
    Editor(u64),
    /// The editor that opens with the picture, which has nothing to say when all went well.
    Opening(u64),
    /// Nowhere: something else is already in front of the person.
    Quiet,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Place {
    /// Folder and name of the preferences.
    Auto,
    File(PathBuf),
}

/// What to do with a finished picture.
pub struct Order {
    pub id: u64,
    pub mode: Mode,
    /// Pixels per DIP of the monitor it came from.
    pub unit: f32,
    pub source: Source,
    /// The same without the watermark, when it has one.
    pub bare: Option<Image>,
    /// Window that owns the clipboard while it is written.
    pub copy: Option<isize>,
    pub save: Option<Place>,
    pub settings: Settings,
    pub sequence: u32,
    /// Goes to the list of recent captures.
    pub keep: bool,
    pub reply: Reply,
}

/// The picture as it is at hand.
pub enum Source {
    Pixels(Image),
    /// From the list of recent captures, which are kept compressed.
    Png(Arc<Vec<u8>>),
}

pub struct Picture {
    pub id: u64,
    pub mode: Mode,
    pub unit: f32,
    pub size: (u32, u32),
    pub thumb: Option<Pixels>,
    pub png: Arc<Vec<u8>>,
    pub bare: Option<Arc<Vec<u8>>>,
    pub copied: Option<bool>,
    pub saved: Option<Result<PathBuf, String>>,
    pub sequence: u32,
    pub keep: bool,
    pub reply: Reply,
    /// The picture could not even be compressed.
    pub failed: Option<String>,
}

/// Pictures are copied one at a time, so the clipboard ends with the last one.
static COPYING: Mutex<()> = Mutex::new(());
/// And saved one at a time, which may take long on a network folder: the next copy does not wait for it. Keeps the last
/// `{seq}` used, which the settings may not know yet.
static SAVING: Mutex<u32> = Mutex::new(0);

/// Runs work in the background.
fn spawn(
    mail: &Mailbox,
    name: &str,
    work: impl FnOnce() -> Done + Send + 'static,
    failed: impl FnOnce() -> Done + Send + 'static,
) {
    let body = job(mail.clone(), work, failed);
    // Compressing and reading need more than the default stack of a small program.
    if let Err(e) = std::thread::Builder::new().name(name.into()).stack_size(4 << 20).spawn(body) {
        log::write("jobs", &format!("could not start: {e}"));
    }
}

/// What is said when the work goes away without an answer.
struct Otherwise<F: FnOnce() -> Done>(Mailbox, Option<F>);

impl<F: FnOnce() -> Done> Drop for Otherwise<F> {
    fn drop(&mut self) {
        if let Some(failed) = self.1.take() {
            log::write("jobs", "a background job failed");
            self.0.post(Note::Job(failed()));
        }
    }
}

/// Whatever happens, something is posted, even if it never runs: a window does not wait for ever.
fn job(mail: Mailbox, work: impl FnOnce() -> Done, failed: impl FnOnce() -> Done) -> impl FnOnce() {
    let answer = Otherwise(mail, Some(failed));
    move || {
        let mut answer = answer;
        if let Ok(done) = gfx::with_com(|| catch_unwind(AssertUnwindSafe(work))) {
            answer.1 = None;
            answer.0.post(Note::Job(done));
        }
    }
}

pub fn picture(mail: &Mailbox, order: Order) {
    let empty = Picture {
        id: order.id,
        mode: order.mode,
        unit: order.unit,
        size: (0, 0),
        thumb: None,
        png: Arc::default(),
        bare: None,
        copied: order.copy.map(|_| false),
        saved: None,
        sequence: order.sequence,
        keep: order.keep,
        reply: order.reply,
        failed: Some("out of memory".into()),
    };
    spawn(
        mail,
        "atlas-picture",
        move || Done::Picture(Box::new(finish(order))),
        move || Done::Picture(Box::new(empty)),
    );
}

fn finish(o: Order) -> Picture {
    let turn = COPYING.lock().unwrap_or_else(|e| e.into_inner());
    let mut p = Picture {
        id: o.id,
        mode: o.mode,
        unit: o.unit,
        size: (0, 0),
        thumb: None,
        png: Arc::default(),
        bare: None,
        copied: None,
        saved: None,
        sequence: o.sequence,
        keep: o.keep,
        reply: o.reply,
        failed: None,
    };
    let ready = match o.source {
        Source::Pixels(i) => gfx::encode_png(i.px()).map(|b| (i, Arc::new(b))),
        Source::Png(b) => gfx::decode_image(&b).map(|px| (Image::new(px), b)),
    };
    let image = match ready {
        Ok((i, png)) => {
            p.png = png;
            i
        }
        Err(e) => {
            log::write("jobs", &format!("PNG: {e}"));
            p.failed = Some(e.message());
            return p;
        }
    };
    let px = image.px();
    p.size = (px.w, px.h);
    p.copied = o.copy.map(|h| output::copy_picture(HWND(h as _), px, &p.png));
    drop(turn);
    p.saved = o.save.map(|place| {
        let mut last = SAVING.lock().unwrap_or_else(|e| e.into_inner());
        p.sequence = p.sequence.max(*last);
        let (path, auto) = match place {
            Place::File(f) => (f, false),
            Place::Auto => (output::next_path(&o.settings, p.sequence), true),
        };
        output::save(px, Some(&p.png), &path, o.settings.jpeg_quality as u32).map(|()| {
            p.sequence += auto as u32;
            *last = p.sequence;
            path
        })
    });
    if o.keep {
        p.thumb = Some(reduced(px));
        p.bare = o.bare.and_then(|i| gfx::encode_png(i.px()).ok()).map(Arc::new);
    }
    p
}

/// Small copy for the lists.
fn reduced(px: &Pixels) -> Pixels {
    let k = (560.0 / px.w as f32).min(320.0 / px.h as f32).min(1.0);
    let side = |n: u32| ((n as f32 * k).round() as u32).max(1);
    if k < 1.0
        && let Ok(s) = gfx::resize(px, side(px.w), side(px.h))
    {
        return s;
    }
    px.clone()
}

/// Reads the captures that the previous version left.
pub fn restore(mail: &Mailbox) {
    let work = || {
        let list = session::take().into_iter().filter_map(|k| {
            let px = gfx::decode_image(&k.png).ok()?;
            let small = reduced(&px);
            Some((k, small))
        });
        Done::Restored(list.collect())
    };
    spawn(mail, "atlas-session", work, || Done::Restored(Vec::new()));
}

/// Reads the text, or the codes, of a picture for a window.
pub fn read(mail: &Mailbox, codes: bool, source: Source, window: u64) {
    use crate::strings::{T, t};
    use overlay::Found;
    let nothing = t(if codes { T::CodeNone } else { T::TextNone });
    let not_read = move || Done::Read { window, found: Found::new(codes, Err(nothing.into())) };
    spawn(
        mail,
        "atlas-read",
        move || {
            let image = match source {
                Source::Pixels(i) => i,
                Source::Png(b) => match gfx::decode_image(&b) {
                    Ok(px) => Image::new(px),
                    Err(e) => return Done::Read { window, found: Found::new(codes, Err(e.message())) },
                },
            };
            let px = image.px();
            let text = if codes {
                match reader::codes(px) {
                    c if c.is_empty() => Err(nothing.into()),
                    c => Ok(c.join("\r\n")),
                }
            } else {
                reader::text(px).map_err(|e| match e {
                    reader::Failure::Unavailable => t(T::TextUnavailable).into(),
                    reader::Failure::Nothing => nothing.into(),
                })
            };
            Done::Read { window, found: Found::new(codes, text) }
        },
        not_read,
    );
}

/// Runs a step of the updater, which reports by itself while it works.
pub fn update(mail: &Mailbox, work: impl FnOnce(&dyn Fn(updater::Step)) -> updater::Step + Send + 'static) {
    let news = mail.clone();
    spawn(
        mail,
        "atlas-update",
        move || Done::Update(work(&|s| news.post(Note::Job(Done::Update(s))))),
        || Done::Update(updater::Step::Failed { why: "internal error".into(), retry: true, needs_admin: false }),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order(s: &Settings, sequence: u32) -> Order {
        let mut px = Pixels::new(900, 300);
        for (i, p) in px.data.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            *p = [(i % 251) as u8, 40, 200, 255];
        }
        Order {
            id: 1,
            mode: Mode::Region,
            unit: 1.0,
            source: Source::Pixels(Image::new(px)),
            bare: None,
            copy: None,
            save: Some(Place::Auto),
            settings: s.clone(),
            sequence,
            keep: true,
            reply: Reply::Card,
        }
    }

    #[test]
    fn whoever_waits_for_a_job_always_hears_from_it() {
        let (mail, notes) = Mailbox::new(Default::default());
        let failed = || Done::Update(updater::Step::Failed { why: String::new(), retry: true, needs_admin: false });
        let good = || Done::Restored(Vec::new());
        // Windows may have no room for another thread, and gives the work back.
        drop(job(mail.clone(), good, failed));
        assert!(matches!(notes.try_recv(), Ok(Note::Job(Done::Update(_)))), "it did not even start");
        job(mail.clone(), || panic!("on purpose"), failed)();
        assert!(matches!(notes.try_recv(), Ok(Note::Job(Done::Update(_)))), "it failed");
        job(mail, good, failed)();
        assert!(matches!(notes.try_recv(), Ok(Note::Job(Done::Restored(_)))));
        assert!(notes.try_recv().is_err(), "once is enough");
    }

    #[test]
    fn a_slow_folder_does_not_hold_the_next_copy() {
        let slow = SAVING.lock().unwrap_or_else(|e| e.into_inner());
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let next = Order { save: None, ..order(&Settings::default(), 3) };
            let _ = tx.send(gfx::with_com(|| finish(next)));
        });
        let p = rx.recv_timeout(std::time::Duration::from_secs(30)).expect("waits for the folder of the other one");
        assert!(p.failed.is_none() && p.png.len() > 100 && p.sequence == 3);
        drop(slow);
    }

    #[test]
    fn saves_with_the_name_and_the_number_of_the_preferences() {
        use atlas_core::settings::ImageFormat;
        gfx::init_com();
        let dir = std::env::temp_dir().join(format!("atlas-salvar-{}", std::process::id()));
        let mut s = Settings {
            save_folder: dir.to_string_lossy().into_owned(),
            file_name_pattern: "{seq}-tela".into(),
            ..Default::default()
        };
        let starts: [(ImageFormat, &[u8]); 3] =
            [(ImageFormat::Png, b"\x89PNG"), (ImageFormat::Jpeg, b"\xff\xd8"), (ImageFormat::Webp, b"RIFF")];
        let mut sequence = 0;
        for (format, start) in starts {
            s.image_format = format;
            let p = finish(order(&s, sequence));
            let path = p.saved.unwrap().unwrap();
            assert_eq!(path.extension().unwrap().to_str(), Some(format.extension()));
            assert!(std::fs::read(&path).unwrap().starts_with(start), "{}", path.display());
            assert!(p.sequence > sequence, "each capture has its number");
            // Not every Windows opens WebP by itself.
            if format != ImageFormat::Webp {
                assert_eq!(gfx::decode_image(&std::fs::read(&path).unwrap()).unwrap().w, 900);
            }
            sequence = p.sequence;
            let small = p.thumb.unwrap();
            assert_eq!((small.w, small.h), (560, 187));
        }
        // The folder cannot be written: the person learns why and the capture is not lost.
        s.save_folder = dir.join("000001-tela.png").join("dentro").to_string_lossy().into_owned();
        std::fs::write(dir.join("000001-tela.png"), b"a file, not a folder").unwrap();
        let p = finish(order(&s, sequence));
        assert!(!p.saved.unwrap().unwrap_err().is_empty());
        assert!(p.png.len() > 100 && p.failed.is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

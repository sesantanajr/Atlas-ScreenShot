//! How much memory the graphics take and give back. Only prints: the numbers depend on the driver of the computer.

use atlas_ui::*;
use windows::Win32::System::ProcessStatus::*;
use windows::Win32::System::Threading::GetCurrentProcess;

fn private() -> f64 {
    let mut m = PROCESS_MEMORY_COUNTERS_EX { cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32, ..Default::default() };
    unsafe {
        let _ = K32GetProcessMemoryInfo(GetCurrentProcess(), &mut m as *mut _ as _, m.cb);
    }
    m.PrivateUsage as f64 / 1048576.0
}

fn cycle(what: &str, driver: Driver, (w, h): (u32, u32)) {
    println!("{what} {w}x{h}: {:.1} MB before", private());
    for i in 0..3 {
        let g = Gfx::new(driver).unwrap();
        let created = private();
        let mut c = Canvas::new(&g).unwrap();
        let mut picture = Pixels::new(w, h);
        picture.data.iter_mut().enumerate().for_each(|(i, b)| *b = (i % 251) as u8 | 0x80);
        let img = Image::new(picture);
        let r = rect(0.0, 0.0, w as f32, h as f32);
        let px = c
            .render(640, 400, 1.0, Color::TRANSPARENT, |p| {
                if what == "picture" {
                    p.image(&img, r, None, true)
                } else {
                    p.fill_round(rect(10.0, 10.0, 500.0, 300.0), 20.0, Color::rgb(0x4F6BF6))
                }
            })
            .unwrap();
        let drawn = private();
        drop((c, px, img));
        let gone = private();
        g.trim();
        let trimmed = private();
        drop(g);
        println!(
            "  {i}: {created:.1} created, {drawn:.1} drawn, {gone:.1} canvas gone, {trimmed:.1} trimmed, {:.1} released",
            private()
        );
    }
}

#[test]
#[ignore = "only prints numbers"]
fn graphics_memory() {
    gfx::init_com();
    let soft = std::env::var("ATLAS_GRAPHICS").is_ok_and(|v| v == "software");
    let d = if soft { Driver::Software } else { Driver::Auto };
    cycle("shape", d, (1920, 1080));
    cycle("picture", d, (1920, 1080));
    cycle("picture", d, (3840, 2160));
}

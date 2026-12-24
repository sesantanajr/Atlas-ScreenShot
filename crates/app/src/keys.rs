//! Global shortcuts. Each one is registered with Windows. A keyboard hook, on its own thread, takes care of what the
//! registration cannot do: Print Screen (which Windows 11 may give to its own tool, and which many notebooks only report
//! when the key goes up), combinations with the Windows key, and shortcuts that are already in use.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, mpsc};
use std::time::{Duration, Instant};

use atlas_core::hotkey::{self, ALT, Binding, CTRL, SHIFT, VK_SNAPSHOT, WIN};
use atlas_core::reg::{self, Root};
use atlas_core::settings::{Action, Settings};
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{
    GetCurrentThread, GetCurrentThreadId, SetThreadPriority, THREAD_PRIORITY_HIGHEST,
};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::w;

use crate::guard;
use crate::instance::{Mailbox, Note, sandbox};

/// Which action each combination starts.
#[derive(Clone, Default)]
pub struct Table {
    map: HashMap<Binding, Action>,
    /// Print Screen with any unassigned modifier also captures.
    any_print: bool,
}

const PRINT: Binding = Binding { mods: 0, vk: VK_SNAPSHOT };

impl Table {
    /// `locked` tells if the shortcut of an action is decided by a policy.
    pub fn build(s: &Settings, locked: impl Fn(Action) -> bool) -> Table {
        let mut t = Table::default();
        let replace = s.replace_print_screen || s.force_print_screen_key;
        t.any_print = replace && (s.allow_print_screen_fallbacks || s.force_print_screen_key);
        let mut add = |b: Option<Binding>, a: Action| {
            let Some(b) = b else { return };
            // Two actions with the same keys: the first one keeps them, unless only the second is managed.
            if t.map.get(&b).is_none_or(|old| locked(a) && !locked(*old)) {
                t.map.insert(b, a);
            }
        };
        let primary = Binding::parse(s.hotkey(Action::Primary));
        if replace || primary != Some(PRINT) {
            add(primary, Action::Primary);
        }
        if replace {
            add(Some(PRINT), Action::Primary);
        }
        for a in Action::ALL {
            if a != Action::Primary && !(a == Action::Ocr && s.disable_ocr) {
                add(Binding::parse(s.hotkey(a)), a);
            }
        }
        if t.any_print {
            // Fn+Print of several notebooks arrives with one of these.
            for mods in [SHIFT, CTRL, WIN] {
                add(Some(Binding { mods, vk: VK_SNAPSHOT }), Action::Primary);
            }
        }
        if s.intercept_win_shift_s {
            add(Some(Binding { mods: WIN | SHIFT, vk: b'S' as u16 }), Action::Primary);
        }
        t
    }

    fn find(&self, b: Binding) -> Option<Action> {
        self.map
            .get(&b)
            .copied()
            .or_else(|| (b.vk == VK_SNAPSHOT && self.any_print).then(|| self.map.get(&PRINT).copied())?)
    }

    /// "keys = action", for the diagnostics.
    pub fn lines(&self) -> Vec<String> {
        self.map.iter().map(|(b, a)| format!("{b} = {a:?}")).collect()
    }

    /// True when the registration with Windows is not enough for this combination.
    fn is_special(b: Binding) -> bool {
        b.vk == VK_SNAPSHOT || b.mods & WIN != 0
    }
}

/// Key event as seen by the hook.
#[derive(Clone, Copy, Debug)]
pub struct Press {
    pub vk: u16,
    pub down: bool,
    pub mods: u8,
    /// Clock of Windows, in milliseconds.
    pub at: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Not ours.
    Pass,
    /// Ours, but it already did its work (a repeated key, or a key going up).
    Swallow,
    Fire(Action),
}

/// Decides what to do with each key.
#[derive(Clone, Default)]
pub struct Filter {
    pub table: Table,
    /// Combinations registered with Windows, which delivers them by itself.
    pub claimed: HashSet<Binding>,
    keys: Down,
}

/// Keys that are down.
#[derive(Clone, Copy, Default)]
struct Down {
    /// Swallowed, and when it last arrived.
    held: Option<(u16, u32)>,
    /// Print Screen, which was not ours when it went down.
    let_go: bool,
}

/// A key that is held repeats at least once a second. After a longer silence it is another press: going up was not seen,
/// because it happened in the lock screen or because the keyboard does not tell.
const REPEAT: u32 = 1200;

impl Filter {
    pub fn decide(&mut self, p: Press) -> Verdict {
        let held = self.keys.held.filter(|h| h.0 == p.vk);
        if !p.down {
            if held.is_some() {
                self.keys.held = None;
                return Verdict::Swallow;
            }
            // Many keyboards only report that Print Screen went up.
            if p.vk == VK_SNAPSHOT
                && !std::mem::take(&mut self.keys.let_go)
                && let Some(a) = self.table.find(Binding { mods: p.mods, vk: p.vk })
            {
                return Verdict::Fire(a);
            }
            return Verdict::Pass;
        }
        if held.is_some_and(|(_, at)| p.at.wrapping_sub(at) < REPEAT) {
            self.keys.held = Some((p.vk, p.at));
            return Verdict::Swallow;
        }
        let b = Binding { mods: p.mods, vk: p.vk };
        match self.table.find(b) {
            Some(a) if Table::is_special(b) || !self.claimed.contains(&b) => {
                self.keys.held = Some((p.vk, p.at));
                Verdict::Fire(a)
            }
            _ => {
                self.ignore(p);
                Verdict::Pass
            }
        }
    }

    /// The key belongs to somebody else, from going down to going up.
    fn ignore(&mut self, p: Press) {
        if p.vk == VK_SNAPSHOT {
            self.keys.let_go = p.down;
        }
    }
}

struct Shared {
    filter: Filter,
    mail: Mailbox,
}

static HOOKED: Mutex<Option<Shared>> = Mutex::new(None);
/// The person is choosing a new shortcut: every key goes to the window.
static PAUSED: AtomicBool = AtomicBool::new(false);
static TESTING: AtomicBool = AtomicBool::new(false);

/// Some keyboards send Print Screen with other codes.
fn normalize(k: &KBDLLHOOKSTRUCT) -> u16 {
    // Text typed by another program (screen keyboards, password managers): the scan code is the character.
    if k.vkCode == VK_PACKET.0 as u32 {
        return VK_PACKET.0;
    }
    let extended = k.flags.contains(LLKHF_EXTENDED);
    if k.vkCode == VK_PRINT.0 as u32 || k.scanCode == 0x54 || (k.scanCode == 0x37 && extended) {
        VK_SNAPSHOT
    } else {
        k.vkCode as u16
    }
}

fn is_modifier(vk: u16) -> bool {
    matches!(vk, 0x10..=0x12 | 0xA0..=0xA5 | 0x5B | 0x5C)
}

fn modifiers() -> u8 {
    let down = |k: VIRTUAL_KEY| unsafe { GetAsyncKeyState(k.0 as i32) } < 0;
    (down(VK_MENU) as u8 * ALT)
        | (down(VK_CONTROL) as u8 * CTRL)
        | (down(VK_SHIFT) as u8 * SHIFT)
        | ((down(VK_LWIN) || down(VK_RWIN)) as u8 * WIN)
}

/// Without another key in between, Windows opens the Start menu when the Windows key goes up.
fn hide_win_key() {
    let key = |flags| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(0xE8), dwFlags: flags, ..Default::default() } },
    };
    unsafe {
        SendInput(&[key(Default::default()), key(KEYEVENTF_KEYUP)], size_of::<INPUT>() as i32);
    }
}

extern "system" fn on_key(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let pass = || unsafe { CallNextHookEx(None, code, wp, lp) };
    if code < 0 {
        return pass();
    }
    let k = unsafe { &*(lp.0 as *const KBDLLHOOKSTRUCT) };
    let (down, vk) = (matches!(wp.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN), normalize(k));
    if is_modifier(vk) || vk == 0xE8 {
        return pass();
    }
    let mods = modifiers();
    let press = Press { vk, down, mods, at: k.time };
    let Ok(mut shared) = HOOKED.lock() else { return pass() };
    let Some(s) = shared.as_mut() else { return pass() };
    if PAUSED.load(Ordering::Relaxed) {
        s.filter.ignore(press);
        drop(shared);
        return pass();
    }
    if TESTING.load(Ordering::Relaxed) {
        s.filter.ignore(press);
        let print = vk == VK_SNAPSHOT;
        if down || print {
            let name =
                if hotkey::key_name(vk).is_some() { Binding { mods, vk }.to_string() } else { format!("0x{vk:02X}") };
            let when = if down { "↓" } else { "↑" };
            s.mail.post(Note::Key(format!("{name}  (VK 0x{:02X}, scan 0x{:02X} {when})", k.vkCode, k.scanCode)));
        }
        drop(shared);
        return if print { LRESULT(1) } else { pass() };
    }
    match s.filter.decide(press) {
        Verdict::Pass => {
            drop(shared);
            pass()
        }
        Verdict::Swallow => LRESULT(1),
        Verdict::Fire(a) => {
            s.mail.post(Note::Hotkey(a));
            drop(shared);
            if mods & WIN != 0 {
                hide_win_key();
            }
            LRESULT(1)
        }
    }
}

struct Hook {
    thread: Option<std::thread::JoinHandle<()>>,
    id: u32,
}

impl Hook {
    fn start() -> Option<Hook> {
        let (tx, rx) = mpsc::channel();
        let thread = std::thread::Builder::new()
            .name("atlas-keys".into())
            .stack_size(256 << 10)
            .spawn(move || unsafe {
                let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
                let module = GetModuleHandleW(None).ok().map(|m| HINSTANCE(m.0));
                let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_key), module, 0);
                let _ = tx.send(hook.is_ok().then(|| GetCurrentThreadId()));
                let Ok(hook) = hook else { return };
                let mut m = MSG::default();
                while GetMessageW(&mut m, None, 0, 0).0 > 0 {}
                let _ = UnhookWindowsHookEx(hook);
            })
            .ok()?;
        let id = rx.recv_timeout(Duration::from_secs(2)).ok().flatten()?;
        Some(Hook { thread: Some(thread), id })
    }
}

impl Drop for Hook {
    fn drop(&mut self) {
        unsafe {
            let _ = PostThreadMessageW(self.id, WM_QUIT, WPARAM(0), LPARAM(0));
        }
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// Where Windows keeps who owns the key. In the sandbox it is a place of the tests, that Windows does not read.
pub fn keyboard() -> String {
    if sandbox() { format!("{}\\Keyboard", guard::user_key()) } else { "Control Panel\\Keyboard".into() }
}
const SNIPPING: &str = "PrintScreenKeyForSnippingEnabled";
/// The value did not exist, which is how Windows 11 comes.
const ABSENT: i32 = -1;

pub struct Keys {
    window: HWND,
    mail: Mailbox,
    table: Table,
    claimed: HashSet<Binding>,
    ids: HashMap<i32, Action>,
    hook: Option<Hook>,
    last: Option<Instant>,
}

impl Keys {
    pub fn new(window: HWND, mail: Mailbox) -> Keys {
        Keys {
            window,
            mail,
            table: Table::default(),
            claimed: HashSet::new(),
            ids: HashMap::new(),
            hook: None,
            last: None,
        }
    }

    /// Applies the shortcuts of the settings. Returns true when some of them could not be registered yet.
    pub fn apply(&mut self, s: &Settings, locked: impl Fn(Action) -> bool) -> bool {
        self.release();
        self.table = Table::build(s, locked);
        self.retry()
    }

    fn release(&mut self) {
        for id in self.ids.keys() {
            unsafe {
                let _ = UnregisterHotKey(Some(self.window), *id);
            }
        }
        self.ids.clear();
        self.claimed.clear();
    }

    /// Registers what is missing. Explorer takes a moment to let Print Screen go.
    pub fn retry(&mut self) -> bool {
        if sandbox() {
            return false;
        }
        let mut next = self.ids.keys().max().map_or(9000, |i| i + 1);
        for (b, a) in &self.table.map {
            // Windows never gives these away: they belong to the hook.
            let reserved = b.mods & WIN != 0;
            if reserved || self.claimed.contains(b) {
                continue;
            }
            let mods = HOT_KEY_MODIFIERS(b.mods as u32) | MOD_NOREPEAT;
            if unsafe { RegisterHotKey(Some(self.window), next, mods, b.vk as u32) }.is_ok() {
                self.ids.insert(next, *a);
                self.claimed.insert(*b);
                next += 1;
            }
        }
        self.publish();
        self.table.map.keys().any(|b| b.mods & WIN == 0 && !self.claimed.contains(b))
    }

    fn publish(&mut self) {
        let needed = TESTING.load(Ordering::Relaxed)
            || self.table.map.keys().any(|b| Table::is_special(*b) || !self.claimed.contains(b));
        if let Ok(mut h) = HOOKED.lock() {
            // The shortcuts may change while a key is down. A new hook has not seen any.
            let keys = h.as_ref().filter(|_| self.hook.is_some()).map(|s| s.filter.keys).unwrap_or_default();
            let filter = Filter { table: self.table.clone(), claimed: self.claimed.clone(), keys };
            *h = needed.then(|| Shared { filter, mail: self.mail.clone() });
        }
        // Without a reason to look at the keyboard, there is no hook.
        if !needed {
            self.hook = None;
        } else if self.hook.is_none() {
            self.hook = Hook::start();
            if self.hook.is_none() {
                atlas_core::log::write(
                    "keys",
                    "The keyboard hook could not be installed; only registered shortcuts work.",
                );
            }
        }
    }

    /// Windows may drop the hook during sleep or while the session is locked.
    pub fn restart(&mut self) -> bool {
        if sandbox() {
            return false;
        }
        self.hook = None;
        self.retry()
    }

    /// Actions whose keys belong to another program. They work through the hook, but the other program loses them.
    pub fn taken(&self) -> Vec<Action> {
        if sandbox() {
            return Vec::new();
        }
        let mut v: Vec<Action> = self
            .table
            .map
            .iter()
            .filter(|(b, _)| !Table::is_special(**b) && !self.claimed.contains(*b))
            .map(|(_, a)| *a)
            .collect();
        v.sort_by_key(|a| *a as u32);
        v.dedup();
        v
    }

    /// Action of a WM_HOTKEY message.
    pub fn registered(&self, id: i32) -> Option<Action> {
        self.ids.get(&id).copied()
    }

    /// The same key can arrive by two ways: only one of them counts.
    pub fn accept(&mut self) -> bool {
        let now = Instant::now();
        let ok = self.last.is_none_or(|t| now - t > Duration::from_millis(260));
        if ok {
            self.last = Some(now);
        }
        ok
    }

    /// Lets a window record any combination, even the ones in use.
    pub fn pause(&mut self, on: bool) {
        if PAUSED.swap(on, Ordering::Relaxed) == on || sandbox() {
            return;
        }
        if on {
            self.release();
        } else {
            self.retry();
        }
    }

    pub fn test(&mut self, on: bool) {
        if TESTING.swap(on, Ordering::Relaxed) == on || sandbox() {
            return;
        }
        if on {
            self.release();
            self.publish();
        } else {
            self.retry();
        }
    }

    /// Short description for the diagnostics report.
    pub fn summary(&self) -> String {
        let n = self.table.map.len();
        match (self.claimed.len(), self.hook.is_some()) {
            (0, false) => "Inactive".into(),
            (0, true) => "Keyboard hook".into(),
            (c, false) => format!("RegisterHotKey ({c}/{n})"),
            (c, true) => format!("RegisterHotKey ({c}/{n}) + keyboard hook"),
        }
    }

    pub fn registered_count(&self) -> usize {
        self.claimed.len()
    }
}

impl Drop for Keys {
    fn drop(&mut self) {
        self.release();
        self.hook = None;
        if let Ok(mut h) = HOOKED.lock() {
            *h = None;
        }
    }
}

/// What the shortcuts of these settings need, for the diagnostics of the command line.
pub fn engine(s: &Settings) -> &'static str {
    let special = Table::build(s, |_| false).map.keys().any(|b| Table::is_special(*b));
    if special { "RegisterHotKey + keyboard hook" } else { "RegisterHotKey" }
}

/// What the option of Windows says now: true if Print Screen opens the tool of Windows. Nothing if nobody ever decided it,
/// and then it depends on the version.
pub fn windows_opens_its_tool() -> Option<bool> {
    reg::get(Root::User, &keyboard(), SNIPPING).and_then(|v| v.as_bool())
}

/// The policy of Windows "Make Print Screen key yieldable", when disabled, does not let any application have the key.
pub fn windows_keeps_the_key() -> bool {
    const POLICIES: &str = "Software\\Policies\\Microsoft\\Windows\\Explorer";
    const WINDOWS: &str = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion";
    let (root, key) = match sandbox() {
        true => (Root::User, format!("{}\\Explorer", guard::user_key())),
        false => (Root::Machine, POLICIES.into()),
    };
    let build = reg::get_text(Root::Machine, WINDOWS, "CurrentBuildNumber").and_then(|b| b.parse().ok()).unwrap_or(0);
    is_kept(build, reg::get(root, &key, "MakePrintScreenKeyYieldable").and_then(|v| v.as_int()))
}

fn is_kept(build: u32, policy: Option<i64>) -> bool {
    const WINDOWS_11_24H2: u32 = 26100;
    build >= WINDOWS_11_24H2 && policy == Some(0)
}

/// Tells Windows 11 who owns the Print Screen key. Returns the value to remember, so the key can be given back later, and
/// if anything changed.
pub fn give_print_key(replace: bool, previous: Option<i32>) -> (Option<i32>, bool) {
    let keyboard = keyboard();
    let now = reg::get(Root::User, &keyboard, SNIPPING).and_then(|v| v.as_int()).map(|v| v as i32);
    let (remember, wanted) = plan_print_key(replace, previous, now);
    if wanted == now {
        return (remember, false);
    }
    match wanted {
        Some(v) => {
            let _ = reg::set_u32(Root::User, &keyboard, SNIPPING, v as u32);
        }
        None => reg::delete_value(Root::User, &keyboard, SNIPPING),
    }
    if sandbox() {
        return (remember, true);
    }
    unsafe {
        let area = w!("Control Panel\\Keyboard");
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            WPARAM(0),
            LPARAM(area.0 as isize),
            SMTO_ABORTIFHUNG,
            180,
            None,
        );
    }
    (remember, true)
}

/// For when the program goes away and nobody can read what the key did before it. If Atlas has it, it goes back to what it
/// does in a new Windows.
pub fn as_in_a_new_windows() -> Option<i32> {
    let now = reg::get(Root::User, &keyboard(), SNIPPING).and_then(|v| v.as_int());
    (now == Some(0)).then_some(ABSENT)
}

/// What to remember and the value the registry should have (none: no value).
fn plan_print_key(replace: bool, previous: Option<i32>, now: Option<i32>) -> (Option<i32>, Option<i32>) {
    match (replace, previous) {
        (true, p) => (Some(p.unwrap_or(now.unwrap_or(ABSENT))), Some(0)),
        (false, Some(ABSENT)) => (None, None),
        (false, Some(p)) => (None, Some(p)),
        (false, None) => (None, now),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b(s: &str) -> Binding {
        Binding::parse(s).unwrap()
    }

    fn press(s: &str, down: bool) -> Press {
        let b = b(s);
        Press { vk: b.vk, down, mods: b.mods, at: 0 }
    }

    fn table(f: impl FnOnce(&mut Settings)) -> Table {
        let mut s = Settings::default();
        f(&mut s);
        Table::build(&s, |_| false)
    }

    #[test]
    fn defaults() {
        let t = table(|_| {});
        assert_eq!(t.find(b("PrintScreen")), Some(Action::Primary));
        assert_eq!(t.find(b("Ctrl+Shift+S")), Some(Action::Region));
        assert_eq!(t.find(b("Alt+PrintScreen")), Some(Action::Window));
        assert_eq!(t.find(b("Ctrl+PrintScreen")), Some(Action::FullScreen));
        // Fn+Print of notebooks.
        assert_eq!(t.find(b("Win+PrintScreen")), Some(Action::Primary));
        assert_eq!(t.find(b("Ctrl+Shift+PrintScreen")), Some(Action::Primary));
        assert_eq!(t.find(b("Win+Shift+S")), None);
        assert_eq!(t.find(b("Ctrl+S")), None);
    }

    #[test]
    fn windows_keeps_print_screen_when_asked() {
        let t = table(|s| s.replace_print_screen = false);
        assert_eq!(t.find(b("PrintScreen")), None);
        assert_eq!(t.find(b("Shift+PrintScreen")), None);
        assert_eq!(t.find(b("Alt+PrintScreen")), Some(Action::Window));
    }

    #[test]
    fn print_screen_still_works_next_to_a_custom_primary_shortcut() {
        let t = table(|s| s.set_hotkey(Action::Primary, "F9"));
        assert_eq!(t.find(b("F9")), Some(Action::Primary));
        assert_eq!(t.find(b("PrintScreen")), Some(Action::Primary));
        let t = table(|s| {
            s.set_hotkey(Action::Primary, "F9");
            s.replace_print_screen = false;
        });
        assert_eq!(t.find(b("F9")), Some(Action::Primary));
        assert_eq!(t.find(b("PrintScreen")), None);
    }

    #[test]
    fn managed_shortcut_wins_a_conflict() {
        let mut s = Settings::default();
        s.set_hotkey(Action::Window, "Ctrl+Shift+S");
        assert_eq!(Table::build(&s, |_| false).find(b("Ctrl+Shift+S")), Some(Action::Region));
        assert_eq!(Table::build(&s, |a| a == Action::Window).find(b("Ctrl+Shift+S")), Some(Action::Window));
    }

    #[test]
    fn text_shortcut_disappears_with_the_feature() {
        let t = table(|s| s.disable_ocr = true);
        assert_eq!(t.find(b("Ctrl+Shift+O")), None);
    }

    fn filter(claimed: &[&str]) -> Filter {
        Filter {
            table: table(|s| s.intercept_win_shift_s = true),
            claimed: claimed.iter().map(|s| b(s)).collect(),
            ..Default::default()
        }
    }

    #[test]
    fn typed_text_is_not_print_screen() {
        let key = |vk: VIRTUAL_KEY, scan: u32, flags| {
            normalize(&KBDLLHOOKSTRUCT { vkCode: vk.0 as u32, scanCode: scan, flags, ..Default::default() })
        };
        let none = KBDLLHOOKSTRUCT_FLAGS(0);
        // The capital T and the character 7, sent as text by another program.
        assert_eq!(key(VK_PACKET, 'T' as u32, LLKHF_INJECTED), VK_PACKET.0);
        assert_eq!(key(VK_PACKET, '7' as u32, LLKHF_INJECTED | LLKHF_EXTENDED), VK_PACKET.0);
        // The key itself, with the codes that keyboards give it.
        assert_eq!(key(VK_PRINT, 0, none), VK_SNAPSHOT);
        assert_eq!(key(VIRTUAL_KEY(VK_SNAPSHOT), 0x37, LLKHF_EXTENDED), VK_SNAPSHOT);
        assert_eq!(key(VIRTUAL_KEY(0xFF), 0x54, none), VK_SNAPSHOT);
        assert_eq!(key(VK_MULTIPLY, 0x37, none), VK_MULTIPLY.0);
    }

    #[test]
    fn registered_shortcuts_are_left_to_windows() {
        let mut f = filter(&["Ctrl+Shift+S", "PrintScreen"]);
        assert_eq!(f.decide(press("Ctrl+Shift+S", true)), Verdict::Pass);
        // Print Screen is always handled here: Windows may open its own tool too.
        assert_eq!(f.decide(press("PrintScreen", true)), Verdict::Fire(Action::Primary));
        let mut f = filter(&[]);
        assert_eq!(f.decide(press("Ctrl+Shift+S", true)), Verdict::Fire(Action::Region));
    }

    #[test]
    fn a_held_key_fires_once() {
        let mut f = filter(&[]);
        assert_eq!(f.decide(press("PrintScreen", true)), Verdict::Fire(Action::Primary));
        assert_eq!(f.decide(press("PrintScreen", true)), Verdict::Swallow);
        assert_eq!(f.decide(press("PrintScreen", false)), Verdict::Swallow);
        assert_eq!(f.decide(press("PrintScreen", true)), Verdict::Fire(Action::Primary));
        // The clock of Windows starts again every 49 days.
        let at = |at: u32| Press { at, ..press("PrintScreen", true) };
        assert_eq!(f.decide(at(u32::MAX - 100)), Verdict::Fire(Action::Primary));
        assert_eq!(f.decide(at(400)), Verdict::Swallow);
        // It went up where nobody could see it: this is another press.
        assert_eq!(f.decide(at(9_000)), Verdict::Fire(Action::Primary));
    }

    #[test]
    fn a_key_that_was_not_ours_stays_that_way_until_it_goes_up() {
        let mut f = Filter { table: table(|s| s.replace_print_screen = false), ..Default::default() };
        assert_eq!(f.decide(press("PrintScreen", true)), Verdict::Pass);
        // Alt went down in the meantime: these are not the keys of the window capture.
        assert_eq!(f.decide(press("Alt+PrintScreen", false)), Verdict::Pass);
        assert_eq!(f.decide(press("Alt+PrintScreen", true)), Verdict::Fire(Action::Window));
        assert_eq!(f.decide(press("Alt+PrintScreen", false)), Verdict::Swallow);
        // A press that a window was recording as a new shortcut.
        f.ignore(press("Alt+PrintScreen", true));
        assert_eq!(f.decide(press("Alt+PrintScreen", false)), Verdict::Pass);
        assert_eq!(f.decide(press("Alt+PrintScreen", false)), Verdict::Fire(Action::Window));
    }

    #[test]
    fn keyboards_that_only_report_the_key_going_up() {
        let mut f = filter(&[]);
        assert_eq!(f.decide(press("Alt+PrintScreen", false)), Verdict::Fire(Action::Window));
        assert_eq!(f.decide(press("PrintScreen", false)), Verdict::Fire(Action::Primary));
        assert_eq!(f.decide(press("Ctrl+Shift+S", false)), Verdict::Pass);
    }

    #[test]
    fn win_shift_s_is_taken_only_when_enabled() {
        assert_eq!(filter(&[]).decide(press("Win+Shift+S", true)), Verdict::Fire(Action::Primary));
        let mut f = Filter { table: table(|_| {}), ..Default::default() };
        assert_eq!(f.decide(press("Win+Shift+S", true)), Verdict::Pass);
    }

    /// The policy exists since Windows 11 24H2, and before that the value means nothing.
    #[test]
    fn windows_may_keep_the_key_for_itself() {
        assert!(is_kept(26100, Some(0)) && is_kept(26300, Some(0)));
        assert!(!is_kept(26100, Some(1)) && !is_kept(26100, None), "this is how Windows comes");
        assert!(!is_kept(22631, Some(0)) && !is_kept(19045, Some(0)));
    }

    #[test]
    fn print_key_is_given_back() {
        // First run on Windows 11, without the value: remember it and take the key.
        assert_eq!(plan_print_key(true, None, None), (Some(ABSENT), Some(0)));
        // Already taken: what is remembered does not change.
        assert_eq!(plan_print_key(true, Some(ABSENT), Some(0)), (Some(ABSENT), Some(0)));
        assert_eq!(plan_print_key(true, None, Some(1)), (Some(1), Some(0)));
        assert_eq!(plan_print_key(false, Some(ABSENT), Some(0)), (None, None));
        assert_eq!(plan_print_key(false, Some(1), Some(0)), (None, Some(1)));
        assert_eq!(plan_print_key(false, None, Some(1)), (None, Some(1)));
    }
}

//! Small, safe wrapper over the Windows registry.

use std::collections::BTreeMap;

use windows::Win32::Foundation::{ERROR_MORE_DATA, ERROR_SUCCESS, FILETIME, WIN32_ERROR};
use windows::Win32::System::Registry::*;
use windows::core::{HSTRING, PCWSTR, PWSTR};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Root {
    Machine,
    User,
}

impl Root {
    fn key(self) -> HKEY {
        match self {
            Root::Machine => HKEY_LOCAL_MACHINE,
            Root::User => HKEY_CURRENT_USER,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Int(i64),
    Str(String),
}

impl Value {
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Int(i) => Some(*i != 0),
            Value::Str(s) => match s.trim() {
                "1" => Some(true),
                "0" => Some(false),
                s if s.eq_ignore_ascii_case("true") => Some(true),
                s if s.eq_ignore_ascii_case("false") => Some(false),
                _ => None,
            },
        }
    }

    pub fn as_int(&self) -> Option<i64> {
        match self {
            Value::Int(i) => Some(*i),
            Value::Str(s) => s.trim().parse().ok(),
        }
    }

    /// Text without surrounding spaces; nothing when it is empty.
    pub fn as_text(&self) -> Option<String> {
        let s = self.to_string().trim().to_owned();
        (!s.is_empty()).then_some(s)
    }
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Int(i) => write!(f, "{i}"),
            Value::Str(s) => write!(f, "{s}"),
        }
    }
}

/// Values of a key. Names keep their case but are compared without it, as Windows does.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Values(BTreeMap<String, (String, Value)>);

impl Values {
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.0.get(&name.to_ascii_lowercase()).map(|v| &v.1)
    }
    pub fn insert(&mut self, name: &str, v: Value) {
        self.0.insert(name.to_ascii_lowercase(), (name.to_owned(), v));
    }
    pub fn remove(&mut self, name: &str) {
        self.0.remove(&name.to_ascii_lowercase());
    }
    pub fn contains(&self, name: &str) -> bool {
        self.0.contains_key(&name.to_ascii_lowercase())
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn iter(&self) -> impl Iterator<Item = (&str, &Value)> {
        self.0.values().map(|(n, v)| (n.as_str(), v))
    }
    pub fn retain(&mut self, f: impl Fn(&str) -> bool) {
        self.0.retain(|_, (n, _)| f(n));
    }
    pub fn bool(&self, name: &str) -> Option<bool> {
        self.get(name)?.as_bool()
    }
    pub fn int(&self, name: &str) -> Option<i64> {
        self.get(name)?.as_int()
    }
    pub fn text(&self, name: &str) -> Option<String> {
        self.get(name)?.as_text()
    }
}

impl<'a> FromIterator<(&'a str, Value)> for Values {
    fn from_iter<T: IntoIterator<Item = (&'a str, Value)>>(iter: T) -> Self {
        let mut v = Values::default();
        for (n, x) in iter {
            v.insert(n, x);
        }
        v
    }
}

struct Key(HKEY);

impl Drop for Key {
    fn drop(&mut self) {
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}

fn open(root: Root, path: &str, access: REG_SAM_FLAGS) -> Option<Key> {
    let mut h = HKEY::default();
    let r = unsafe { RegOpenKeyExW(root.key(), &HSTRING::from(path), None, access | KEY_WOW64_64KEY, &mut h) };
    (r == ERROR_SUCCESS).then_some(Key(h))
}

fn create(root: Root, path: &str) -> Result<Key, String> {
    let mut h = HKEY::default();
    let r = unsafe {
        RegCreateKeyExW(
            root.key(),
            &HSTRING::from(path),
            None,
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE | KEY_WOW64_64KEY,
            None,
            &mut h,
            None,
        )
    };
    check(r).map(|_| Key(h))
}

fn check(r: WIN32_ERROR) -> Result<(), String> {
    if r == ERROR_SUCCESS { Ok(()) } else { Err(windows::core::Error::from(r.to_hresult()).message()) }
}

fn decode(kind: REG_VALUE_TYPE, data: &[u8]) -> Option<Value> {
    match kind {
        REG_DWORD if data.len() >= 4 => Some(Value::Int(u32::from_le_bytes(data[..4].try_into().unwrap()) as i64)),
        REG_QWORD if data.len() >= 8 => Some(Value::Int(i64::from_le_bytes(data[..8].try_into().unwrap()))),
        REG_SZ | REG_EXPAND_SZ | REG_MULTI_SZ => {
            let units: Vec<u16> = data.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
            let end = units.iter().position(|c| *c == 0).unwrap_or(units.len());
            Some(Value::Str(String::from_utf16_lossy(&units[..end])))
        }
        _ => None,
    }
}

pub fn exists(root: Root, path: &str) -> bool {
    open(root, path, KEY_READ).is_some()
}

/// When a value of this key changed for the last time, in ticks.
pub fn last_write(root: Root, path: &str) -> Option<i64> {
    let k = open(root, path, KEY_READ)?;
    let mut t = FILETIME::default();
    let r = unsafe { RegQueryInfoKeyW(k.0, None, None, None, None, None, None, None, None, None, None, Some(&mut t)) };
    (r == ERROR_SUCCESS).then(|| crate::time::from_file_time(t))
}

/// Every value of a key; empty when it does not exist.
pub fn values(root: Root, path: &str) -> Values {
    let mut out = Values::default();
    let Some(k) = open(root, path, KEY_READ) else { return out };
    let mut i = 0;
    loop {
        let mut name = vec![0u16; 16384];
        let mut name_len = name.len() as u32;
        let mut data = vec![0u8; 4096];
        loop {
            let mut len = data.len() as u32;
            let mut kind = 0u32;
            name_len = name_len.max(name.len() as u32);
            let r = unsafe {
                RegEnumValueW(
                    k.0,
                    i,
                    Some(PWSTR(name.as_mut_ptr())),
                    &mut name_len,
                    None,
                    Some(&mut kind),
                    Some(data.as_mut_ptr()),
                    Some(&mut len),
                )
            };
            if r == ERROR_MORE_DATA && data.len() < 1 << 20 {
                data.resize((len as usize).max(data.len() * 2), 0);
                continue;
            }
            if r != ERROR_SUCCESS {
                return out;
            }
            if let Some(v) = decode(REG_VALUE_TYPE(kind), &data[..len as usize]) {
                out.insert(&String::from_utf16_lossy(&name[..name_len as usize]), v);
            }
            break;
        }
        i += 1;
    }
}

pub fn get(root: Root, path: &str, name: &str) -> Option<Value> {
    let k = open(root, path, KEY_READ)?;
    let mut data = vec![0u8; 1024];
    loop {
        let mut len = data.len() as u32;
        let mut kind = REG_VALUE_TYPE(0);
        let r = unsafe {
            RegQueryValueExW(k.0, &HSTRING::from(name), None, Some(&mut kind), Some(data.as_mut_ptr()), Some(&mut len))
        };
        if r == ERROR_MORE_DATA {
            data.resize(len as usize + 2, 0);
            continue;
        }
        return if r == ERROR_SUCCESS { decode(kind, &data[..len as usize]) } else { None };
    }
}

pub fn get_text(root: Root, path: &str, name: &str) -> Option<String> {
    get(root, path, name)?.as_text()
}

pub fn set_text(root: Root, path: &str, name: &str, v: &str) -> Result<(), String> {
    let k = create(root, path)?;
    let bytes: Vec<u8> = v.encode_utf16().chain(Some(0)).flat_map(u16::to_le_bytes).collect();
    check(unsafe { RegSetValueExW(k.0, &HSTRING::from(name), None, REG_SZ, Some(&bytes)) })
}

pub fn set_u32(root: Root, path: &str, name: &str, v: u32) -> Result<(), String> {
    let k = create(root, path)?;
    check(unsafe { RegSetValueExW(k.0, &HSTRING::from(name), None, REG_DWORD, Some(&v.to_le_bytes())) })
}

pub fn delete_value(root: Root, path: &str, name: &str) {
    if let Some(k) = open(root, path, KEY_SET_VALUE) {
        unsafe {
            let _ = RegDeleteValueW(k.0, &HSTRING::from(name));
        }
    }
}

pub fn delete_tree(root: Root, path: &str) {
    unsafe {
        let _ = RegDeleteTreeW(root.key(), &HSTRING::from(path));
    }
}

/// Names of the subkeys of a key.
pub fn subkeys(root: Root, path: &str) -> Vec<String> {
    let mut out = Vec::new();
    let Some(k) = open(root, path, KEY_READ) else { return out };
    for i in 0.. {
        let mut name = [0u16; 256];
        let mut len = name.len() as u32;
        let r = unsafe { RegEnumKeyExW(k.0, i, Some(PWSTR(name.as_mut_ptr())), &mut len, None, None, None, None) };
        if r != ERROR_SUCCESS {
            break;
        }
        out.push(String::from_utf16_lossy(&name[..len as usize]));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_in_a_private_key() {
        let path = format!("Software\\AtlasScreenShotTests\\{}", std::process::id());
        set_text(Root::User, &path, "Name", "olá").unwrap();
        set_u32(Root::User, &path, "Flag", 1).unwrap();
        assert_eq!(get_text(Root::User, &path, "name").as_deref(), Some("olá"));
        let v = values(Root::User, &path);
        assert_eq!(v.bool("FLAG"), Some(true));
        assert_eq!(v.iter().count(), 2);
        let ago = crate::time::now_ticks() - last_write(Root::User, &path).unwrap();
        assert!(ago.abs() < 60 * crate::time::TICKS_PER_SECOND, "{ago}");
        delete_value(Root::User, &path, "Flag");
        assert!(get(Root::User, &path, "Flag").is_none());
        delete_tree(Root::User, "Software\\AtlasScreenShotTests");
        assert!(!exists(Root::User, &path));
    }

    #[test]
    fn text_values_convert_like_the_old_version() {
        assert_eq!(Value::Str(" 1 ".into()).as_bool(), Some(true));
        assert_eq!(Value::Str("FALSE".into()).as_bool(), Some(false));
        assert_eq!(Value::Str("maybe".into()).as_bool(), None);
        assert_eq!(Value::Str(" 24 ".into()).as_int(), Some(24));
        assert_eq!(Value::Str("  ".into()).as_text(), None);
    }
}

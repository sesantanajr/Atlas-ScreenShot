//! Dates without a time zone database: Windows does the conversions.

use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
use windows::Win32::System::SystemInformation::{GetLocalTime, GetSystemTime, GetTickCount64};
use windows::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToFileTime, SystemTimeToTzSpecificLocalTime};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Date {
    pub year: u16,
    pub month: u16,
    pub day: u16,
    pub hour: u16,
    pub minute: u16,
    pub second: u16,
    pub ms: u16,
}

impl From<SYSTEMTIME> for Date {
    fn from(t: SYSTEMTIME) -> Date {
        Date {
            year: t.wYear,
            month: t.wMonth,
            day: t.wDay,
            hour: t.wHour,
            minute: t.wMinute,
            second: t.wSecond,
            ms: t.wMilliseconds,
        }
    }
}

pub fn local_now() -> Date {
    unsafe { GetLocalTime() }.into()
}

pub fn utc_now() -> Date {
    unsafe { GetSystemTime() }.into()
}

const TICKS_1601: i64 = 504_911_232_000_000_000;

impl Date {
    fn system(self) -> SYSTEMTIME {
        SYSTEMTIME {
            wYear: self.year,
            wMonth: self.month,
            wDayOfWeek: 0,
            wDay: self.day,
            wHour: self.hour,
            wMinute: self.minute,
            wSecond: self.second,
            wMilliseconds: self.ms,
        }
    }

    /// Ticks of 100 ns since year 1: the unit used by the values that 1.x wrote in the registry.
    pub fn ticks(self) -> i64 {
        let mut f = FILETIME::default();
        unsafe {
            if SystemTimeToFileTime(&self.system(), &mut f).is_err() {
                return 0;
            }
        }
        from_file_time(f)
    }

    pub fn from_ticks(t: i64) -> Option<Date> {
        let t = t.checked_sub(TICKS_1601).filter(|t| *t >= 0)?;
        let f = FILETIME { dwLowDateTime: t as u32, dwHighDateTime: (t >> 32) as u32 };
        let mut s = SYSTEMTIME::default();
        unsafe { FileTimeToSystemTime(&f, &mut s).ok()? };
        Some(s.into())
    }

    /// Same instant in the time zone of the computer.
    pub fn to_local(self) -> Date {
        let mut s = SYSTEMTIME::default();
        match unsafe { SystemTimeToTzSpecificLocalTime(None, &self.system(), &mut s) } {
            Ok(()) => s.into(),
            Err(_) => self,
        }
    }

    pub fn iso(self) -> String {
        format!("{}T{}.{:03}Z", self.ymd(), self.hms(':'), self.ms)
    }

    pub fn ymd(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    pub fn hms(self, sep: char) -> String {
        format!("{:02}{sep}{:02}{sep}{:02}", self.hour, self.minute, self.second)
    }

    /// Reads "2026-12-14T21:03:11.1234567Z" (any number of decimals, optional Z). The value is taken as UTC.
    pub fn parse_iso(s: &str) -> Option<Date> {
        let s = s.trim().trim_end_matches('Z');
        let (d, t) = s.split_once('T')?;
        let t = t.split(['+']).next()?;
        let mut d = d.split('-').map(|x| x.parse::<u16>().ok());
        let (hms, frac) = t.split_once('.').unwrap_or((t, "0"));
        let mut h = hms.split(':').map(|x| x.parse::<u16>().ok());
        let ms = format!("{frac:0<3}").get(..3)?.parse().ok()?;
        Some(Date {
            year: d.next()??,
            month: d.next()??,
            day: d.next()??,
            hour: h.next()??,
            minute: h.next()??,
            second: h.next()??,
            ms,
        })
    }
}

pub const TICKS_PER_SECOND: i64 = 10_000_000;

pub fn now_ticks() -> i64 {
    utc_now().ticks()
}

/// Ticks of a date of the file system or of the registry.
pub fn from_file_time(f: FILETIME) -> i64 {
    (((f.dwHighDateTime as i64) << 32) | f.dwLowDateTime as i64) + TICKS_1601
}

/// When Windows started.
pub fn booted_ticks() -> i64 {
    now_ticks() - unsafe { GetTickCount64() } as i64 * (TICKS_PER_SECOND / 1000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks_match_dotnet() {
        // new DateTime(2026, 12, 14, 21, 3, 11, DateTimeKind.Utc).Ticks
        let d = Date::parse_iso("2026-12-14T21:03:11.0000000Z").unwrap();
        assert_eq!(d.ticks(), 639_328_789_910_000_000);
        // new DateTime(1970, 1, 1).Ticks
        assert_eq!(Date::parse_iso("1970-01-01T00:00:00Z").unwrap().ticks(), 621_355_968_000_000_000);
        assert_eq!(Date::from_ticks(d.ticks()), Some(d));
    }

    #[test]
    fn iso_round_trip() {
        let d = Date::parse_iso("2026-12-14T21:03:11.123Z").unwrap();
        assert_eq!(d.iso(), "2026-12-14T21:03:11.123Z");
        assert_eq!(Date::parse_iso("lixo"), None);
        assert_eq!(Date::parse_iso(""), None);
    }
}

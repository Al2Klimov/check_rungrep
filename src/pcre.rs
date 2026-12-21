#![allow(
    non_camel_case_types,
    non_upper_case_globals,
    non_snake_case,
    dead_code
)]
#![allow(clippy::all)]

mod ffi {
    include!(concat!(env!("OUT_DIR"), "/pcre2_bindings.rs"));
}

use std::fmt;
use std::ptr;

/// A compiled PCRE2 regular expression (byte-oriented matching).
pub(crate) struct Regex {
    pattern: String,
    code: *mut ffi::pcre2_code_8,
}

#[derive(Debug)]
pub(crate) struct Error {
    message: String,
    offset: usize,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (at offset {})", self.message, self.offset)
    }
}

fn error_message(code: i32) -> String {
    let mut buf = [0u8; 256];
    let len = unsafe { ffi::pcre2_get_error_message_8(code, buf.as_mut_ptr(), buf.len()) };
    if len < 0 {
        return format!("PCRE2 error {}", code);
    }
    String::from_utf8_lossy(&buf[..len as usize]).into_owned()
}

impl Regex {
    pub(crate) fn new(pattern: &str) -> Result<Self, Error> {
        let mut errcode: i32 = 0;
        let mut erroffset: usize = 0;

        let code = unsafe {
            ffi::pcre2_compile_8(
                pattern.as_ptr(),
                pattern.len(),
                0,
                &mut errcode,
                &mut erroffset,
                ptr::null_mut(),
            )
        };

        if code.is_null() {
            return Err(Error {
                message: error_message(errcode),
                offset: erroffset,
            });
        }

        Ok(Self {
            pattern: pattern.to_owned(),
            code,
        })
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.pattern
    }

    /// Counts non-overlapping matches in `data`.
    pub(crate) fn count_matches(&self, data: &[u8]) -> usize {
        let match_data =
            unsafe { ffi::pcre2_match_data_create_from_pattern_8(self.code, ptr::null_mut()) };
        if match_data.is_null() {
            return 0;
        }

        let mut count = 0;
        let mut start = 0;

        while start <= data.len() {
            let rc = unsafe {
                ffi::pcre2_match_8(
                    self.code,
                    data.as_ptr(),
                    data.len(),
                    start,
                    0,
                    match_data,
                    ptr::null_mut(),
                )
            };
            if rc < 0 {
                break;
            }

            let ovector = unsafe { ffi::pcre2_get_ovector_pointer_8(match_data) };
            let (from, to) = unsafe { (*ovector, *ovector.add(1)) };

            count += 1;
            start = if to > from { to } else { to + 1 };
        }

        unsafe { ffi::pcre2_match_data_free_8(match_data) };
        count
    }
}

impl Drop for Regex {
    fn drop(&mut self) {
        unsafe { ffi::pcre2_code_free_8(self.code) };
    }
}

impl fmt::Display for Regex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.pattern)
    }
}

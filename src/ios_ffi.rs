//! C interface used by the iOS client.
use std::ffi::{c_char, CStr};

/// Returns -1 for no match. Matching scores are nonnegative for nonempty matches.
///
/// # Safety
/// Both pointers must reference valid, NUL-terminated strings for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn luma_search_score(query: *const c_char, title: *const c_char) -> i32 {
    if query.is_null() || title.is_null() {
        return -1;
    }
    let (Ok(query), Ok(title)) = (
        CStr::from_ptr(query).to_str(),
        CStr::from_ptr(title).to_str(),
    ) else {
        return -1;
    };
    fuzzy_score(query, title)
}

fn fuzzy_score(query: &str, title: &str) -> i32 {
    // Reserve -1 for no match even if the ranking algorithm returns a negative score.
    crate::fuzzy::score(query, title).map_or(-1, |score| score.saturating_add(100_000).max(0))
}

#[cfg(feature = "mobile-git")]
mod git {
    use std::ffi::{c_char, CStr, CString};
    use std::path::Path;

    /// Returns null on success, otherwise an owned error message.
    /// Caller supplies valid NUL-terminated strings and frees the result.
    #[no_mangle]
    pub unsafe extern "C" fn luma_git_sync(
        path: *const c_char,
        url: *const c_char,
        token: *const c_char,
    ) -> *mut c_char {
        if path.is_null() || url.is_null() || token.is_null() {
            return CString::new("Invalid arguments").unwrap().into_raw();
        }
        let strings = (
            CStr::from_ptr(path).to_str(),
            CStr::from_ptr(url).to_str(),
            CStr::from_ptr(token).to_str(),
        );
        let result = match strings {
            (Ok(path), Ok(url), Ok(token)) => crate::mobile_git::sync(Path::new(path), url, token),
            _ => Err("Invalid UTF-8".to_owned()),
        };
        match result {
            Ok(()) => std::ptr::null_mut(),
            Err(e) => CString::new(e.replace('\0', " ")).unwrap().into_raw(),
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn luma_git_error_free(message: *mut c_char) {
        if !message.is_null() {
            drop(CString::from_raw(message));
        }
    }
}

#[no_mangle]
pub extern "C" fn luma_theme_count() -> usize {
    crate::palettes::BUILTINS.len()
}

#[no_mangle]
pub extern "C" fn luma_theme_color(index: usize, slot: usize) -> u32 {
    crate::palettes::BUILTINS
        .get(index)
        .and_then(|p| p.colors.get(slot))
        .copied()
        .unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn luma_theme_dark(index: usize) -> bool {
    crate::palettes::BUILTINS.get(index).is_some_and(|p| p.dark)
}

#[no_mangle]
pub extern "C" fn luma_theme_name(index: usize) -> *const c_char {
    const VALUES: &[&std::ffi::CStr] = &[
        c"Gruvbox Dark",
        c"Gruvbox Light",
        c"Nord",
        c"Catppuccin Mocha",
        c"Tokyo Night",
        c"One Dark Pro",
        c"Dracula Official",
        c"GitHub Dark",
        c"GitHub Light",
    ];
    VALUES.get(index).map_or(std::ptr::null(), |s| s.as_ptr())
}

#[no_mangle]
pub extern "C" fn luma_theme_id(index: usize) -> *const c_char {
    const VALUES: &[&std::ffi::CStr] = &[
        c"gruvbox-dark",
        c"gruvbox-light",
        c"nord",
        c"catppuccin-mocha",
        c"tokyo-night",
        c"one-dark-pro",
        c"dracula",
        c"github-dark",
        c"github-light",
    ];
    VALUES.get(index).map_or(std::ptr::null(), |s| s.as_ptr())
}

#[cfg(test)]
mod palette_tests {
    use super::*;
    #[test]
    fn exported_theme_names_match_shared_palettes() {
        for (i, palette) in crate::palettes::BUILTINS.iter().enumerate() {
            unsafe {
                assert_eq!(
                    CStr::from_ptr(luma_theme_name(i)).to_str().unwrap(),
                    palette.name
                );
                assert_eq!(
                    CStr::from_ptr(luma_theme_id(i)).to_str().unwrap(),
                    palette.id
                );
            }
        }
    }
}

#[cfg(feature = "mobile-reader")]
#[no_mangle]
pub unsafe extern "C" fn luma_markdown_html(source: *const c_char) -> *mut c_char {
    if source.is_null() {
        return std::ptr::null_mut();
    }
    let Ok(source) = CStr::from_ptr(source).to_str() else {
        return std::ptr::null_mut();
    };
    std::ffi::CString::new(crate::reader::render(source).replace('\0', "�"))
        .unwrap()
        .into_raw()
}

#[cfg(feature = "mobile-reader")]
#[no_mangle]
pub unsafe extern "C" fn luma_markdown_free(html: *mut c_char) {
    if !html.is_null() {
        drop(std::ffi::CString::from_raw(html));
    }
}

// Emscripten copies the result into a JS string before the next call.
use std::cell::RefCell;
use std::ffi::{c_char, CStr, CString};
use std::path::Path;

thread_local! {
    static RESULT: RefCell<CString> = RefCell::default();
}

#[no_mangle]
unsafe extern "C" fn finance_api(dir: *const c_char, form: *const c_char) -> *const c_char {
    // SAFETY: ccall keeps both NUL-terminated UTF-8 strings alive for this call.
    let (dir, form) = unsafe { (CStr::from_ptr(dir), CStr::from_ptr(form)) };
    let body = form.to_str().unwrap();
    let output = super::api(
        Path::new(dir.to_str().unwrap()),
        (!body.is_empty()).then_some(body),
    )
    .unwrap_or_else(|error| format!("!{error}"));
    RESULT.with(|result| {
        let mut result = result.borrow_mut();
        *result = CString::new(output).unwrap();
        result.as_ptr()
    })
}

#[test]
fn browser_api_reads_writes_and_reports_errors() {
    let dir = std::env::temp_dir().join(format!("pages-finanzas-{}", std::process::id()));
    let path = CString::new(dir.to_str().unwrap()).unwrap();
    let call = |form: &str| {
        let form = CString::new(form).unwrap();
        // SAFETY: both strings live through the call and we copy the result immediately.
        unsafe { CStr::from_ptr(finance_api(path.as_ptr(), form.as_ptr())) }
            .to_str()
            .unwrap()
            .to_owned()
    };
    assert!(call("").contains(r#""months":[]"#));
    assert!(call("action=month&month=2026-12&income=1500&budget=120").contains(r#""income":1500"#));
    assert!(call("action=settings&vatRate=99999").starts_with('!'));
    assert!(call("").contains(r#""income":1500"#));
    std::fs::remove_dir_all(dir).unwrap();
}

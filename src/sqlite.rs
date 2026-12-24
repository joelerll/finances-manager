//! Minimal binding to the system SQLite library. Each operation owns a connection.
use super::Res;
use std::{
    ffi::{c_char, c_int, c_void, CStr, CString},
    path::Path,
    ptr,
};

type Handle = *mut c_void;
#[cfg_attr(not(target_os = "emscripten"), link(name = "sqlite3"))]
extern "C" {
    fn sqlite3_open(path: *const c_char, db: *mut Handle) -> c_int;
    fn sqlite3_close(db: Handle) -> c_int;
    fn sqlite3_errmsg(db: Handle) -> *const c_char;
    fn sqlite3_busy_timeout(db: Handle, ms: c_int) -> c_int;
    fn sqlite3_prepare_v2(
        db: Handle,
        sql: *const c_char,
        len: c_int,
        stmt: *mut Handle,
        tail: *mut *const c_char,
    ) -> c_int;
    fn sqlite3_finalize(stmt: Handle) -> c_int;
    fn sqlite3_bind_text(
        stmt: Handle,
        index: c_int,
        value: *const c_char,
        len: c_int,
        destroy: Option<unsafe extern "C" fn(Handle)>,
    ) -> c_int;
    fn sqlite3_bind_parameter_count(stmt: Handle) -> c_int;
    fn sqlite3_step(stmt: Handle) -> c_int;
    fn sqlite3_column_count(stmt: Handle) -> c_int;
    fn sqlite3_column_text(stmt: Handle, i: c_int) -> *const c_char;
}
pub struct Db(Handle);
struct Statement(Handle);
impl Drop for Statement {
    fn drop(&mut self) {
        unsafe {
            sqlite3_finalize(self.0);
        }
    }
}
impl Drop for Db {
    fn drop(&mut self) {
        unsafe {
            sqlite3_close(self.0);
        }
    }
}
impl Db {
    pub fn open(path: &Path) -> Res<Self> {
        let path = CString::new(path.as_os_str().as_encoded_bytes()).map_err(|e| e.to_string())?;
        let mut raw = ptr::null_mut();
        // SAFETY: path is NUL-terminated, SQLite initializes the handle even on failure.
        unsafe {
            let code = sqlite3_open(path.as_ptr(), &mut raw);
            if raw.is_null() {
                return Err("No se pudo abrir SQLite".into());
            }
            let db = Self(raw);
            if code != 0 || sqlite3_busy_timeout(raw, 5000) != 0 {
                return Err(db.error());
            }
            Ok(db)
        }
    }
    fn error(&self) -> String {
        unsafe {
            CStr::from_ptr(sqlite3_errmsg(self.0))
                .to_string_lossy()
                .into_owned()
        }
    }
    pub fn query(&self, sql: &str, args: &[&str]) -> Res<Vec<Vec<String>>> {
        let sql = CString::new(sql).map_err(|e| e.to_string())?;
        let mut raw = ptr::null_mut();
        // SAFETY: every statement is finalized before args go out of scope (SQLITE_STATIC).
        // Column values are copied while the statement is positioned on the current row.
        unsafe {
            if sqlite3_prepare_v2(self.0, sql.as_ptr(), -1, &mut raw, ptr::null_mut()) != 0
                || raw.is_null()
            {
                return Err(self.error());
            }
            let _guard = Statement(raw);
            if sqlite3_bind_parameter_count(raw) as usize != args.len() {
                return Err("Cantidad incorrecta de parámetros SQL".into());
            }
            for (i, v) in args.iter().enumerate() {
                let len = v.len().try_into().map_err(|_| "Valor demasiado largo")?;
                if sqlite3_bind_text(raw, i as i32 + 1, v.as_ptr().cast(), len, None) != 0 {
                    return Err(self.error());
                }
            }
            let mut rows = vec![];
            loop {
                match sqlite3_step(raw) {
                    100 => {
                        let mut row = vec![];
                        for i in 0..sqlite3_column_count(raw) {
                            let p = sqlite3_column_text(raw, i);
                            row.push(if p.is_null() {
                                String::new()
                            } else {
                                CStr::from_ptr(p)
                                    .to_str()
                                    .map_err(|e| e.to_string())?
                                    .to_owned()
                            })
                        }
                        rows.push(row)
                    }
                    101 => return Ok(rows),
                    _ => return Err(self.error()),
                }
            }
        }
    }
    pub fn scalar(&self, sql: &str, args: &[&str]) -> Res<String> {
        self.query(sql, args)?
            .into_iter()
            .next()
            .and_then(|r| r.into_iter().next())
            .ok_or("Registro inexistente".into())
    }
}

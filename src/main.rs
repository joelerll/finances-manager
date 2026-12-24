use std::{
    env,
    io::{self, BufRead, BufReader, Read, Write},
    net::TcpListener,
    path::Path,
    process::{Command, ExitCode},
    time::Duration,
};

const HOST: &str = "127.0.0.1:8788";
fn main() -> ExitCode {
    match execute() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error: {e}");
            ExitCode::FAILURE
        }
    }
}
fn execute() -> Result<(), String> {
    let args: Vec<_> = env::args().skip(1).collect();
    let data = env::var_os("FINANZAS_DIR").unwrap_or_else(|| "data".into());
    let dir = Path::new(&data);
    match args.first().map(String::as_str) {
        Some("importar" | "importar-casa") if args.len() == 2 => {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            let stage = dir.join(format!(".import-{}", std::process::id()));
            std::fs::create_dir(&stage).map_err(|e| e.to_string())?;
            let result = Command::new("python3")
                .arg("scripts/import_xlsx.py")
                .arg(&args[1])
                .arg(&stage)
                .args((args[0] == "importar-casa").then_some("--solo-casa"))
                .output()
                .map_err(|e| e.to_string())
                .and_then(|out| {
                    if !out.status.success() {
                        return Err(String::from_utf8_lossy(&out.stderr).into_owned());
                    }
                    if args[0] == "importar-casa" {
                        finanzas::import_house(dir, &stage)
                    } else {
                        finanzas::import(dir, &stage)
                    }
                });
            std::fs::remove_dir_all(&stage).map_err(|e| e.to_string())?;
            println!("{}", result?);
        }
        Some(cmd @ ("importar" | "importar-casa")) => {
            return Err(format!("Uso: finanzas {cmd} archivo.xlsx"))
        }
        Some("vista") => {
            let path = dir.join("resumen.html");
            let json = finanzas::api(dir, None)?;
            std::fs::write(&path, preview(&json)).map_err(|e| e.to_string())?;
            println!("Vista privada de solo lectura en {}", path.display());
        }
        Some("web") => serve(dir).map_err(|e| e.to_string())?,
        _ => {
            if matches!(
                args.first().map(String::as_str),
                Some("ayuda" | "--help" | "-h")
            ) {
                println!("finanzas importar archivo.xlsx\nfinanzas importar-casa archivo.xlsx\nfinanzas web\nfinanzas vista\n");
                println!("{}", finanzas::run(dir, &["ayuda".into()])?);
            } else {
                println!("{}", finanzas::run(dir, &args)?);
            }
        }
    }
    Ok(())
}
fn preview(json: &str) -> String {
    // Never allow a transaction name to close the embedded JSON script.
    let safe = json.replace('<', r"\u003c");
    include_str!("../web/index.html")
        .replace(r#"<link rel="stylesheet" href="/style.css">"#,
                 &format!("<style>{} #newMonth,#settings,#add,tr>:last-child,.write{{display:none!important}}</style>",include_str!("../web/style.css")))
        .replace(r#"<script defer src="/app.js"></script>"#,"")
        .replace("Resumen mensual","Resumen mensual · Solo lectura")
        .replace("</body>",&format!(r#"<script type="application/json" id="snapshot">{safe}</script><script>{}</script></body>"#,include_str!("../web/app.js")))
}

fn serve(dir: &Path) -> io::Result<()> {
    let bind = env::var("FINANZAS_BIND").unwrap_or_else(|_| HOST.into());
    let listener = TcpListener::bind(bind)?;
    println!("Finanzas en http://{HOST} · Ctrl+C para salir");
    std::thread::scope(|scope| {
        for stream in listener.incoming() {
            let mut stream = stream?;
            stream.set_read_timeout(Some(Duration::from_secs(5)))?;
            stream.set_write_timeout(Some(Duration::from_secs(5)))?;
            scope.spawn(move || {
                let reply = response(dir, &stream);
                let _ = stream.write_all(reply.as_bytes());
            });
        }
        Ok(())
    })
}
fn response(dir: &Path, input: impl Read) -> String {
    let (status, mime, body) = match route(dir, input) {
        Ok((mime, body)) => ("200 OK", mime, body),
        Err(msg) if msg == "404" => ("404 Not Found", "text/plain", "No encontrado".into()),
        Err(msg) => ("400 Bad Request", "text/plain", msg),
    };
    format!("HTTP/1.1 {status}\r\nContent-Type: {mime}; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nContent-Security-Policy: default-src 'self'; img-src 'self' data:; object-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'\r\nConnection: close\r\n\r\n{body}",body.len())
}
fn route(dir: &Path, input: impl Read) -> Result<(&'static str, String), String> {
    let mut reader = BufReader::new(input.take(81920));
    let mut lines = (&mut reader).lines();
    let first = lines.next().and_then(Result::ok).ok_or("Petición vacía")?;
    let mut parts = first.split_whitespace();
    let method = parts.next().ok_or("Falta método")?;
    let path = parts.next().ok_or("Falta ruta")?.split('?').next().unwrap();
    let mut headers = std::collections::HashMap::new();
    loop {
        let line = lines
            .next()
            .and_then(Result::ok)
            .ok_or("Cabeceras incompletas")?;
        if line.is_empty() {
            break;
        }
        let (name, value) = line.split_once(':').ok_or("Cabecera inválida")?;
        if headers
            .insert(name.to_ascii_lowercase(), value.trim().to_owned())
            .is_some()
        {
            return Err("Cabecera duplicada".into());
        }
    }
    let header = |name: &str| headers.get(name).map(String::as_str).unwrap_or("");
    if header("host") != HOST {
        return Err("Host inválido".into());
    }
    match (method, path) {
        ("GET", "/") => Ok(("text/html", include_str!("../web/index.html").into())),
        ("GET", "/gantt") => Ok(("text/html", include_str!("../web/gantt.html").into())),
        ("GET", "/style.css") => Ok(("text/css", include_str!("../web/style.css").into())),
        ("GET", "/app.js") => Ok(("text/javascript", include_str!("../web/app.js").into())),
        ("GET", p) if (1..=5).any(|n| p == format!("/progress/F{n}.js")) => Ok((
            "text/javascript",
            std::fs::read_to_string(&p[1..]).map_err(|e| e.to_string())?,
        )),
        ("GET", "/api") => Ok(("application/json", finanzas::api(dir, None)?)),
        ("POST", "/api") => {
            if header("origin") != format!("http://{HOST}")
                || header("content-type").split(';').next()
                    != Some("application/x-www-form-urlencoded")
                || headers.contains_key("transfer-encoding")
            {
                return Err("Origen o formato no permitido".into());
            }
            let len: usize = header("content-length")
                .parse()
                .map_err(|_| "Falta longitud")?;
            if len > 65536 {
                return Err("Formulario demasiado grande".into());
            }
            let mut buf = vec![0; len];
            reader
                .read_exact(&mut buf)
                .map_err(|_| "Formulario incompleto")?;
            let body = std::str::from_utf8(&buf).map_err(|_| "Se requiere UTF-8")?;
            Ok(("application/json", finanzas::api(dir, Some(body))?))
        }
        _ => Err("404".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preview_is_self_contained() {
        let html = preview(r#"{"name":"</script><div>"}"#);
        assert!(html.contains(r#"\u003c/script>"#));
        assert!(!html.contains(r#"src="/app.js""#));
        assert!(html.contains("Solo lectura"));
    }
    #[test]
    fn web_and_cli() {
        let dir = env::temp_dir().join(format!("web-finanzas-{}", std::process::id()));
        let get = |path: &str| {
            response(
                &dir,
                format!("GET {path} HTTP/1.1\r\nHost: {HOST}\r\n\r\n").as_bytes(),
            )
        };
        for path in [
            "/",
            "/gantt",
            "/app.js",
            "/style.css",
            "/progress/F1.js?t=1",
        ] {
            assert!(get(path).starts_with("HTTP/1.1 200"), "{path}")
        }
        assert!(get("/progress/../data/transactions.tsv").starts_with("HTTP/1.1 404"));
        assert!(response(
            &dir,
            "GET /api HTTP/1.1\r\nHost: 0.0.0.0:8788\r\n\r\n".as_bytes()
        )
        .starts_with("HTTP/1.1 400"));
        let body = "action=month&month=2026-10&income=12345&budget=9000";
        let post = |origin: &str| {
            response(&dir,format!("POST /api HTTP/1.1\r\nHost: {HOST}\r\nOrigin: {origin}\r\nContent-Type: application/x-www-form-urlencoded;charset=UTF-8\r\nContent-Length: {}\r\n\r\n{body}",body.len()).as_bytes())
        };
        assert!(post("https://example.com").starts_with("HTTP/1.1 400"));
        assert!(post(&format!("http://{HOST}")).starts_with("HTTP/1.1 200"));
        assert!(finanzas::run(&dir, &["resumen".into(), "2026-10".into()])
            .unwrap()
            .contains("123.45"));
        assert!(get("/api").contains("\"budget\":9000"));
        std::fs::remove_dir_all(dir).unwrap();
    }
}

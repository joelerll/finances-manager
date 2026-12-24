#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
target=wasm32-unknown-emscripten
out=target/pages
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cargo rustc --locked --release --lib --target "$target" --crate-type staticlib
curl --proto '=https' -fsSL --retry 3 https://www.sqlite.org/2026/sqlite-amalgamation-3550000.zip -o "$tmp/sqlite.zip"
python3 - "$tmp/sqlite.zip" <<'PYTHON'
import hashlib, pathlib, sys
digest = hashlib.sha3_256(pathlib.Path(sys.argv[1]).read_bytes()).hexdigest()
if digest != 'd1ae05ff834bde94ce8d795034d3727ea12fae09711b96703539ba580b824214':
    sys.exit("Integridad de SQLite incorrecta")
PYTHON
unzip -q "$tmp/sqlite.zip" -d "$tmp"
mkdir "$tmp/site"
emcc -O2 -fwasm-exceptions --no-entry -sMODULARIZE -sEXPORT_NAME=createFinance \
    -sENVIRONMENT=web -sDYNAMIC_EXECUTION=0 -sALLOW_MEMORY_GROWTH -sSTACK_SIZE=8388608 -sFORCE_FILESYSTEM \
    -sEXPORTED_FUNCTIONS=_finance_api -sEXPORTED_RUNTIME_METHODS=ccall,FS \
    -DSQLITE_THREADSAFE=0 -DSQLITE_OMIT_LOAD_EXTENSION -DSQLITE_TEMP_STORE=3 \
    "target/$target/release/libfinanzas.a" "$tmp/sqlite-amalgamation-3550000/sqlite3.c" \
    -o "$tmp/site/finance.js"
cp web/app.js web/pages.js web/style.css "$tmp/site/"
sed -e 's/<html lang="es">/<html lang="es" data-storage="browser">/' \
    -e "/^<meta charset=/a <meta http-equiv='Content-Security-Policy' content=\"default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; connect-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline'; base-uri 'none'; form-action 'none'; object-src 'none'\"><meta name='referrer' content='no-referrer'>" \
    -e 's|href="/style.css"|href="./style.css"|' \
    -e 's|<script defer src="/app.js"></script>|<script defer src="./finance.js"></script><script defer src="./pages.js"></script><script defer src="./app.js"></script>|' \
    web/index.html > "$tmp/site/index.html"
rm -rf "$out"
mv "$tmp/site" "$out"

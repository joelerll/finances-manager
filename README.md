# Finanzas

[**Abrir Finanzas en GitHub Pages ↗**](https://joelerll.github.io/finances-manager/)

Gestiona tus ingresos y gastos en USD, define tus propios meses contables y proyecta cuánto tendrás que pagar. La interfaz web y la CLI comparten la misma lógica en Rust.

## Uso en el navegador

Abre la aplicación y pulsa **+** en el calendario para crear tu primer mes. Rust y SQLite se ejecutan en el navegador mediante WebAssembly. Tus datos se guardan en IndexedDB y las preferencias en localStorage.

**Los datos no se sincronizan entre dispositivos ni con la versión local.** Antes de cambiar de navegador o borrar los datos del sitio, descarga una copia desde **Configuraciones → Datos de este navegador**.

- Para restaurar, importa una copia propia `.sqlite3` o `.finanzas` en una base vacía.
- Para cifrar la base y las nuevas copias, activa **Cifrar datos y copias** después de importar. Guarda la contraseña en un lugar seguro. Si la pierdes, no podrás recuperar los datos cifrados.

## Ejecución local

Elige una de estas opciones y abre [Finanzas en localhost](http://127.0.0.1:8788).

**Docker Compose v2**

```sh
mkdir -p data
export FINANZAS_UID=$(id -u) FINANZAS_GID=$(id -g)
docker compose up -d --build
```

**Rust y CLI**

Necesitas Rust 1.89+ y SQLite 3.38+ con funciones JSON y bibliotecas de desarrollo. La importación de Excel requiere Python 3.10+.

```sh
cargo run -- web
```

Desde la terminal puedes consultar el resumen con `cargo run -- resumen` o importar un libro compatible en una base vacía con `cargo run -- importar libro.xlsx`.

La versión local guarda los datos sin cifrar en `data/finanzas.sqlite3`. Detén el servidor antes de copiar la base para respaldarla. Mantén los archivos financieros fuera de Git.

## Desarrollo y despliegue

- **Desarrollo local** — `sh scripts/web-dev.sh` reinicia el servidor al detectar cambios.
- **Verificación** — Ejecuta `./scripts/lint`, `cargo test --locked` y `node scripts/check_ui.cjs`.
- **GitHub Pages** — Selecciona **GitHub Actions** en **Settings → Pages**. El [workflow de despliegue](.github/workflows/static.yml) compila, prueba y publica la aplicación con cada push a `main`.

[Seguridad y privacidad](SECURITY.md) · [Guía de publicación segura](docs/SEGURIDAD.md)

# Preparación para publicar Finanzas

**Publica únicamente la copia independiente de la rama principal.** El repositorio de trabajo y sus respaldos históricos siguen siendo privados. Eliminar un archivo del último commit deja accesibles sus versiones antiguas.

## Correcciones y recomendaciones

| Ticket | Cambio aplicado | Recomendación |
| --- | --- | --- |
| SEC-01 | Se preparó un repositorio independiente con un único commit inicial de autor genérico, a partir de archivos versionados. | Conecta únicamente esa copia a un repositorio nuevo y vacío. Evita mezclar ramas o etiquetas del historial privado. |
| SEC-02 | Se sustituyeron los ejemplos de correos por importes, comercios, fechas e identificadores ficticios. El libro privado de prueba se indica mediante una variable de entorno. | Utiliza ejemplos inventados en pruebas, incidencias y capturas. |
| SEC-03 | Se retiró el identificador de sesión de Codex de `tmux.sh`. El script lee `CODEX_THREAD_ID` o reanuda la última sesión. | Mantén los identificadores en el entorno local. |
| SEC-04 | Git excluye bases, diarios de SQLite, exportaciones, copias cifradas, perfiles y archivos de credenciales. | Conserva los datos fuera del repositorio mediante `FINANZAS_DIR` y revisa los archivos preparados para cada commit. |
| SEC-05 | Se añadió un detector de patrones y nombres privados al hook de commit, lint, CI y despliegue. El modo histórico revisa mensajes y archivos de los commits alcanzables. | Activa el hook en cada clon. Una revisión manual sigue siendo necesaria para datos personales y formatos desconocidos. |
| SEC-06 | Las acciones y el instalador de Emscripten se fijaron por commit. La compilación comprueba el SHA3-256 del ZIP de SQLite antes de extraerlo. npm usa un archivo de bloqueo con integridad y scripts desactivados. | Revisa los cambios de versiones y hashes juntos. Se sigue confiando en el entorno de compilación, los binarios que descarga el instalador y las imágenes base de Docker. |
| SEC-07 | Pages limita scripts y conexiones al mismo origen, permite WebAssembly y restringe imágenes a recursos locales y datos incrustados. La aplicación rechaza abrir la base dentro de un marco. | Usa un origen dedicado. La política permite estilos en línea. Si controlas el servidor, añade también la directiva HTTP `frame-ancestors 'none'`. |
| SEC-08 | Los bancos muestran distintivos locales o un PNG subido por el usuario. La interfaz ignora las URL antiguas. | Sustituye los enlaces guardados por archivos propios o restaura el distintivo. |
| SEC-09 | Pages permite cifrar IndexedDB y las copias nuevas con Web Crypto, AES-GCM de 256 bits, IV aleatorio de 96 bits por operación y PBKDF2-SHA-256 con 600 000 iteraciones y sal aleatoria de 128 bits. | Activa el cifrado en Configuraciones, guarda tu contraseña y prueba restaurar una copia. SQLite nativo, las preferencias y los archivos anteriores quedan fuera del cifrado. |
| SEC-10 | Se añadieron la [política de seguridad y privacidad](../SECURITY.md) y las instrucciones de respaldo en el [README](../README.md). | Habilita los informes privados de vulnerabilidades en GitHub antes de anunciar el proyecto. |

## Comprobaciones antes de subir código

Ejecuta estos comandos dentro del clon destinado a publicación. Revisa el hook antes de habilitarlo en un clon nuevo.

```sh
git status --short
git log --all --format='%h %an <%ae> %s'
git ls-files
git config --local core.hooksPath .githooks
python3 scripts/check_secrets.py --history
./scripts/lint
cargo test --locked
node scripts/check_ui.cjs
```

En la primera publicación, comprueba que solo exista el commit inicial y que tanto el autor como el correo sean públicos. En GitHub, activa la protección contra envíos de secretos y los informes privados, restringe los despliegues a la rama principal y exige la revisión de cambios en workflows. CI se ejecuta después del envío. Si algo privado ya salió del equipo, retira el acceso y revoca las credenciales afectadas antes de limpiar el historial.

## Pruebas de la corrección

Pasaron las 33 pruebas Rust, las dos de importación, la interfaz simulada, la vista HTML con un mes ficticio, el detector y el lint disponible. Se instaló Playwright desde la caché con el archivo de bloqueo. La prueba de almacenamiento usó Web Crypto real con simulaciones de IndexedDB y SQLite. Cubrió contraseña incorrecta, copia alterada, restauración, desactivación y cambios concurrentes.

Queda ejecutar la compilación completa de Pages y su prueba de Chrome en GitHub Actions, y verificar Docker con Buildx. El flujo de Pages comprueba la persistencia, la política de scripts, la exportación cifrada y el desbloqueo antes de publicar. Estos controles no garantizan que se detecte todo dato privado.

## Referencias para mantenimiento

- El [sitio de SQLite](https://sqlite.org/download.html) publica las sumas SHA3-256. El instalador fijado corresponde a [Emscripten 4.0.15](https://github.com/emscripten-core/emsdk/commit/389a68bc35dcff7ebae4614e1615099dafda00d1).
- La [guía de GitHub Actions](https://docs.github.com/en/actions/reference/security/secure-use) explica la fijación por SHA completo.
- [OWASP](https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html) documenta los parámetros de PBKDF2 y [MDN](https://developer.mozilla.org/en-US/docs/Web/API/AesGcmParams) explica el uso del IV de AES-GCM.

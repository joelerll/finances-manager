# Finanzas

Panel personal en USD. La CLI y el servidor llaman a la misma biblioteca Rust para validar, guardar y calcular. La web usa HTML, JavaScript y CSS locales.

## Arranque

Desde la raíz del proyecto con Rust 1.89 o posterior, SQLite 3.38+ con funciones JSON con biblioteca de desarrollo (libsqlite3-dev en Debian) y Python 3.10+ para la importación inicial.

```sh
# Solo si todavía no existe data/ con datos
cargo run -- importar *.xlsx

cargo run -- resumen
cargo run -- web
```

Para desarrollo, usa `sh scripts/web-dev.sh` en lugar de `cargo run -- web`. El script instala `cargo-watch` si hace falta y reinicia el servidor al cambiar `src/`, `web/`, `Cargo.toml` o `Cargo.lock`. La primera instalación requiere conexión a crates.io. Las sesiones nuevas de `./tmux.sh` usan este comando. Si ya tienes una abierta, detén el servidor con Ctrl+C y ejecuta el script en ese panel.

Abre [Finanzas](http://127.0.0.1:8788). La aplicación acepta únicamente esa dirección local. Detén el servidor con Ctrl+C. Usa el botón + del calendario para crear un mes, **Editar mes** para configurar ingresos y presupuesto, y el lápiz de cada fila para editar o eliminar. Recarga la página para ver cambios realizados desde la terminal.

Para consultar una copia interactiva sin servidor, ejecuta `cargo run -- vista` y abre `data/resumen.html`. Vuelve a generarla tras cada cambio. Contiene todos los datos financieros sin cifrar. El directorio `data/` y los XLSX están excluidos de Git. Respalda `data/finanzas.sqlite3` con la aplicación detenida. La primera ejecución migra los TSV de la versión anterior en una sola transacción. Los TSV se conservan como respaldo original. Los cambios posteriores se escriben exclusivamente en SQLite. Puedes elegir un directorio distinto mediante `FINANZAS_DIR`, preferiblemente fuera del repositorio.

## GitHub Pages

La versión estática ejecuta Rust y SQLite en WebAssembly. Funciona sin el servidor de la CLI. IndexedDB conserva el archivo SQLite en el navegador y localStorage guarda la paleta, el nombre y el icono de la aplicación. La web local y Docker siguen usando la base de `data/`. Los dos modos no se sincronizan.

1. Revisa [la guía de publicación segura](docs/SEGURIDAD.md) y mantén fuera de Git tus archivos financieros.
2. En **Settings → Pages → Build and deployment**, elige **GitHub Actions** como origen.
3. Sube los cambios con [static.yml](.github/workflows/static.yml) a `main`. Cada push a esa rama inicia el despliegue. Para repetirlo manualmente, elige **Actions → Finanzas en GitHub Pages → Run workflow** y selecciona `main`.
4. El flujo compila, verifica en Chrome que los datos sobreviven a una recarga y publica los seis archivos de `target/pages/`. Abre el enlace del despliegue.

**Para llevar tus datos al navegador**, crea una copia coherente de la base local con el siguiente comando y selecciona el archivo resultante en **Configuraciones → Datos de este navegador** antes de guardar el primer cambio.

```sh
python3 -c 'import sqlite3; sqlite3.connect("file:data/finanzas.sqlite3?mode=ro", uri=True).backup(sqlite3.connect("data/copia-pages.sqlite3"))'
```

Importa únicamente copias propias. La importación se hace en el dispositivo y solo en una base vacía. También puedes empezar desde cero con el botón **+** del calendario. Descarga una copia periódicamente y antes de borrar datos del sitio o cambiar de navegador.

Para proteger la base y las nuevas copias en Pages, abre **Configuraciones → Datos de este navegador → Cifrar datos y copias**. Si vas a importar SQLite, impórtala antes de activar el cifrado. Elige una contraseña única de al menos 12 caracteres y guárdala en un gestor. Usa **Bloquear** al terminar y cierra las demás pestañas. Para restaurar, importa el archivo `.finanzas` en una base vacía e introduce la contraseña. Si la pierdes, no hay recuperación. Las copias SQLite anteriores siguen en claro. Consulta [SECURITY.md](SECURITY.md) para conocer los límites.

Cada navegador y perfil conserva su propia base. Las rutas separan los nombres de almacenamiento, pero otras páginas del mismo origen pueden acceder a esos datos. Para finanzas privadas usa un dominio dedicado o un origen donde controles todos los sitios.

Para compilar localmente necesitas Rust, Emscripten 4.0.15 activado, Python 3, curl y unzip. El script descarga SQLite y genera los archivos estáticos en `target/pages/`. Sírvelos por HTTP o HTTPS con el tipo MIME `application/wasm` para el archivo WebAssembly.

```sh
rustup target add wasm32-unknown-emscripten
./scripts/build-pages.sh
```

## Docker Compose

Usa Docker con Compose v2 y BuildKit. El puerto 8788 debe estar libre. Si ya tienes el servidor de desarrollo activo, ambos usan el mismo puerto. Desde la raíz del proyecto ejecuta lo siguiente.

```sh
mkdir -p data
export FINANZAS_UID=$(id -u) FINANZAS_GID=$(id -g)
docker compose up -d --build
docker compose logs finanzas
```

Abre [Finanzas](http://127.0.0.1:8788). Compose monta `./data` en `/data` y conserva la base SQLite al ejecutar `docker compose down`. El contenedor usa UID y GID 1000 por defecto. En Linux, las variables anteriores permiten escribir con los permisos del dueño de los datos. Haz una copia de seguridad antes de actualizar una base existente.

La imagen incluye la CLI y el importador. Los libros de Excel y las finanzas privadas quedan fuera de la imagen. Para importar un libro en una base vacía, monta el archivo en modo lectura.

```sh
docker compose run --rm -v "$PWD/libro.xlsx:/libro.xlsx:ro" finanzas importar /libro.xlsx
docker compose run --rm finanzas resumen
```

## Meses contables

Para cambiar el rango de un mes existente, selecciónalo y pulsa **Editar fechas** debajo del selector. Ajusta **Fecha de inicio** y **Fecha de fin** y pulsa **Guardar**. En **+ → Crear mes**, al seleccionar el mes se propone por defecto el rango del 25 del mes anterior al 24 del mes elegido, ambos incluidos. Por ejemplo, **Enero 2027** abarca del 25 de diciembre de 2026 al 24 de enero de 2027. Puedes cambiar las dos fechas antes de guardar.

Los meses anteriores conservan sus fechas de calendario hasta que los edites. Los rangos personalizados tienen prioridad sobre el calendario y no pueden cruzarse entre sí. Al guardar un rango, los movimientos ordinarios registrados en su mes de calendario pasan al período que cubre su fecha. Los movimientos sin otro período disponible siguen en el mes asignado y el gráfico indica los gastos fuera del rango. Al ingresar una fecha o pegar un correo se sugiere el mes correspondiente. Puedes corregirlo manualmente.

Los gastos fijos y las cuotas conservan su mes contable. Los cobros pendientes se ajustan al día correspondiente dentro del rango. Las cuotas pagadas conservan su fecha.

En la CLI usa `cargo run -- mes 2026-12 1500 900 2026-11-25 2026-12-24`. Si omites las fechas, se conserva el rango existente o se crea el mes calendario.

## Gráficas anuales

En **Gráficas anuales** selecciona el año contable. **Mes** compara los doce meses. **Semana** agrupa de lunes a domingo y permite elegir el año completo o un mes. **Día** muestra las fechas del mes contable elegido. Selecciona una barra para consultar el desglose. El segundo gráfico compara la contribución de Gastos, Casa y Gastos futuros al total del período.

El total proyectado suma lo pagado, las transacciones pendientes (incluidas las cuotas), el calendario de abonos de Casa y los gastos futuros con **Fecha prevista**. Para los meses que aún no existen se estiman los próximos gastos fijos por día de cobro en el calendario. Los cargos ya registrados se cuentan una sola vez. Los movimientos usan su mes contable. Los abonos y las proyecciones usan el rango que contiene su fecha o el mes calendario si no hay rango.

Un abono de Casa y una transacción de Casa con igual mes e importe se consideran un solo gasto. Se usa la fecha de la transacción y se considera pagado si cualquiera está marcado como pagado. Es una coincidencia estimada. La gráfica indica cuántas detectó y no modifica los registros. No se incluyen estimaciones de vivienda sin calendario ni consumos variables hipotéticos.

Las proyecciones sin fecha se presentan por separado con el total anual que resultaría de incluirlas. Para asignarles una fecha, edita cada transacción en **Gastos futuros**.

## Menús

- **Gastos del mes** suma solo los movimientos pagados del mes seleccionado fuera del grupo Casa. Los pagos pendientes tienen su propio indicador.
- **Gastos fijos del mes** muestra cuántos gastos recurrentes y cuotas de diferidos corresponden al mes seleccionado, con los importes totales, pendientes y pagados. Pulsa el título para ver el detalle.
- **Gastos por día** agrupa esos gastos por fecha. Selecciona una barra para ver el monto. Los movimientos del mes contable con fecha fuera del mes aparecen por separado debajo del gráfico.
- **Saldo en bancos** suma los saldos actuales de todas las cuentas de ahorro, independientemente del mes seleccionado. El enlace abre Bancos. Si faltan saldos, el panel indica cuántas cuentas incluye el total parcial.

- **Transacciones** permite crear y editar movimientos, cambiar el mes contable y filtrar por categoría, origen de pago y estado. Los selectores de categoría y método de pago muestran el catálogo completo. La última opción permite crear un nombre al guardar. Al editar una cuota, estos cambios solo afectan a esa cuota.
- **Categorías** administra categorías y métodos de pago. El grupo de una categoría determina si se contabiliza en Gastos o Casa. Renombrarla conserva las relaciones con los movimientos anteriores.
- **Bancos** permite crear y editar bancos, cuentas de ahorros y tarjetas. Elige un alias para cada cuenta o tarjeta. Evita introducir números completos. El origen que selecciones en cada movimiento determina qué tarjeta o cuenta recibe el cargo.
- En **Bancos → Cuenta de ahorros → Editar** puedes registrar el saldo actual en USD. Es un dato manual que se mantiene al cambiar de mes y al registrar movimientos. Deja el campo vacío para indicar que desconoces el saldo o escribe 0 si la cuenta está en cero. En la CLI el saldo es el último argumento opcional de `cuenta`. Si lo omites al editar, se conserva el importe anterior.
- En **Gastos por mes**, pulsa un mes para ver los movimientos de la tarjeta. Los importes se agrupan por mes contable y separan pagados y pendientes. El día de corte se ajusta al último día disponible del mes. El cupo es el máximo configurado. No se calcula la deuda ni el crédito disponible.
- La migración asocia los pagos con método Tarjeta a la tarjeta del nombre indicado y conserva el banco de las transferencias como referencia histórica. Solo las cuentas de ahorros y tarjetas se pueden seleccionar como origen. Puedes dejar el campo sin asociar para el efectivo. Si el archivo no proporciona límites ni días de corte, completa esos datos en **Bancos → Editar** en cada tarjeta.

## Nombre e icono

En **Configuraciones → Nombre e icono de la aplicación**, escribe un nombre y elige una imagen PNG, JPEG o WebP de hasta 5 MB. Puedes cambiar solo uno de los dos. **Guardar cambios** actualiza el menú y la pestaña del navegador. **Restablecer** recupera el nombre Finanzas y el icono original. La preferencia se guarda en el navegador, igual que la paleta.

## IVA

En **Configuraciones → Editar porcentaje** puedes cambiar el IVA inicial del 15 %. La terminal permite consultarlo con `cargo run -- iva` y cambiarlo con `cargo run -- iva 12.50`.

En una transacción o gasto fijo, escribe el monto sin impuesto y marca **Aplica IVA**. Con 15 %, $100 pasan a $115. Al editar el monto verás la base y al salir del campo volverás a ver el total. Desmarcar la casilla recupera la base. Si el monto del correo ya incluye IVA, deja la casilla desmarcada.

Cada movimiento conserva el porcentaje aplicado. En una compra diferida, el IVA se suma una sola vez antes de dividir el total en cuotas. En la terminal, `editar` recibe el total y conserva el IVA registrado si mantienes ese importe.

## Diferir un gasto

En **Transacciones**, abre un gasto o crea uno. Escribe el importe original y elige **Diferir gasto** a 3, 6, 9 o 12 meses. El recargo es un importe total opcional en USD. Si lo dejas vacío, será cero. Verás el total y la distribución de centavos antes de guardar.

El primer pago sustituye al gasto original en el mes contable elegido. En la web, al elegir el plazo, se propone la primera cuota como pendiente. Puedes marcarla como pagada. La CLI conserva el estado del movimiento original. Las cuotas siguientes se crean pendientes, incluso si hay que crear nuevos meses. Los meses nuevos parten de ingresos y presupuesto a cero. Si el día original no existe en un mes, se usa el último día de ese mes.

Abre una cuota para ver el calendario completo, cambiar su estado y consultar cuánto falta. Las cuotas liquidadas permanecen en el historial. Para corregir el importe o el plazo, **Deshacer diferido** restaura el importe sin recargo y mantiene el estado de la primera cuota. Solo está disponible si las cuotas posteriores siguen pendientes.

```sh
# Usa el ID del movimiento que devuelva listar
cargo run -- diferir ID 6 12.50
cargo run -- pagar ID_CUOTA
cargo run -- pendiente ID_CUOTA
cargo run -- deshacer-diferido ID_CUOTA
```

## Casa

La importación inicial incluye la hoja Casa si está presente. Si la base ya tiene movimientos y aún no tiene un calendario de vivienda, usa `cargo run -- importar-casa *.xlsx`. El comando rechaza una segunda importación para proteger los cambios.

- **Casa** usa las casillas de la columna A para calcular el capital abonado, incluida la reserva. Papeleo y extras se muestran aparte. El subtotal de extras sigue la fórmula H7 del libro e identifica el concepto de I8 que queda fuera de ella.
- La entrada pendiente se desglosa en abonos futuros y aporte adicional. El préstamo estimado es la diferencia entre el precio y la meta de entrada. La tasa y la cuota posible proceden de la hoja.
- **Revisar** muestra abonos pendientes que coinciden en mes e importe con un movimiento pagado del grupo Casa. Comprueba el comprobante antes de marcarlo pagado. Los dos registros son independientes.
- `cargo run -- casa` muestra el resumen y el calendario. `cargo run -- casa N 1` marca el abono N pagado y `cargo run -- casa N 0` lo deja pendiente. La reserva es el número 0.

## Gastos futuros

Abre **Gastos futuros → Nuevo proyecto** y dale un nombre, por ejemplo *Viaje a Canadá*. En **Añadir transacción** registra cada partida y su monto previsto. Puedes añadir una categoría, un método de pago, una cuenta o tarjeta y notas. El proyecto muestra el total de las partidas que quedan por trasladar, sin afectar los presupuestos mensuales.

Para desglosar una transacción, pulsa **Añadir concepto**. Escribe el nombre y el monto de cada concepto. Puedes pegar varios enlaces HTTP o HTTPS, uno por línea, o dejar ese campo vacío. Si solo hay un monto, el nombre del concepto también es opcional. El total es la suma de los conceptos. Al mover la transacción se conserva el desglose original con sus enlaces en un solo movimiento.

Usa **Mover al mes** en una partida o **Mover todo al mes** en el proyecto. Se propone el mes contable que incluye la fecha de hoy. Si no existe, se usa el mes seleccionado. Puedes cambiar el destino y elegir una fecha dentro del rango. Si aún no tienes meses, puedes crear uno desde el proyecto.

Al guardar, las partidas salen de la proyección y aparecen en **Transacciones** como pendientes, con el nombre del proyecto en las notas. Marca cada una como pagada cuando corresponda. Eliminar un proyecto conserva los movimientos ya trasladados.

## Gastos fijos

En **Gastos fijos** elige un mes para ver sus gastos mensuales y cuotas de diferidos. En **Pendientes sin repetición**, usa **Repetir cada mes** para convertir un movimiento existente, por ejemplo uno de la plantilla de enero. Se conserva su primer registro. Para quitar un pendiente individual, elige **Editar → Eliminar**.

**Añadir gasto fijo** crea un pendiente mensual el día de cobro que elijas del 1 al 31. El primer cobro debe caer en la fecha de inicio o después. Si omites el inicio, empieza en la fecha inicial del mes contable seleccionado. Si omites el fin, continúa indefinidamente. Se incluye la fecha final. El gasto aparece en los meses registrados y al crear meses nuevos. El día 31 se ajusta al final de los meses cortos.

**Cambiar día** recalcula los cobros pendientes y futuros de la serie dentro del período indicado. Se conservan las fechas de los pagos realizados. Editar o eliminar una transacción afecta solo a ese mes. **Eliminar repetición** quita los pendientes de esa serie desde el mes seleccionado y conserva los movimientos anteriores y los ya pagados. Los diferidos conservan su calendario de cuotas.

En la CLI usa `fijo ID_MOVIMIENTO [FECHA_FIN]` para repetir una transacción, `fijos` para listar las series, `fijo cobro ID_FIJO DIA` para cambiar el día y `fijo eliminar ID_FIJO MES` para detener una repetición.

## Registrar un pago desde un correo

Para pagos educativos desde una cuenta de ahorros de Banco Bolivariano, pega el aviso de 24online en **Nueva transacción**. Se usa el importe principal y el nombre de la institución. Completa la fecha y revisa el mes contable. Si tienes varias cuentas de ahorros en ese banco, selecciona la que usaste.

En **Nueva transacción**, pega un aviso de compra por internet de Bankard (Banco Bolivariano) o un aviso de compra de PeiGo, Banco del Pacífico o PacifiCard. El formulario lee el establecimiento, la fecha y el monto en dólares. Si el mes contable existe, lo selecciona. Revisa la tarjeta, el método de pago y la categoría antes de pulsar **Guardar**. La categoría se sugiere cuando las compras anteriores del mismo comercio coinciden. El texto se procesa en el navegador y queda fuera de la transacción.

## Logos de bancos

La aplicación usa distintivos locales. En **Bancos → Editar** puedes subir un PNG, JPEG o WebP de hasta 5 MB. Se guarda en SQLite como PNG de 80 × 80. Los enlaces antiguos se conservan hasta que los reemplaces o restaures el distintivo y nunca se solicitan al proveedor.

## Terminal

```sh
cargo run -- ayuda
cargo run -- resumen 2026-12
cargo run -- listar 2026-12
# Ejemplo aislado de tu contabilidad
export FINANZAS_DIR="$(mktemp -d)"
cargo run -- mes 2027-02 2000 650
cargo run -- agregar 2027-02 2027-02-03 "Café" Comida 3.50 Efectivo
cargo run -- editar 1 2027-02 2027-02-03 "Café" Comida 3.75 Tarjeta Visa 0 "Por pagar"
cargo run -- copiar 2027-02 2027-03
cargo run -- eliminar 1
unset FINANZAS_DIR
```

`copiar` duplica los movimientos ordinarios como pendientes y omite los gastos fijos y las cuotas de diferidos. El destino puede tener ambos, pero debe estar libre de movimientos ordinarios. Conserva el día si existe y ajusta al último día en meses más cortos. Configura ingresos y presupuesto del destino con `mes`.

### Catálogos desde la terminal

Usa `cargo run -- catalogo` para ver los identificadores. Sustituye `nuevo` o `nueva` por el ID para editar. El siguiente ejemplo se ejecuta en un directorio vacío y usa los IDs que SQLite asigna en ese orden.

```sh
export FINANZAS_DIR="$(mktemp -d)"
cargo run -- banco nuevo "Mi banco"
cargo run -- cuenta nueva 1 Ahorros 250.75
cargo run -- tarjeta nueva 1 Principal 1000.00 25
cargo run -- categoria nueva Transporte gasto
cargo run -- agregar 2027-02 2027-02-08 Taxi Transporte 4.50 Tarjeta '#3'
cargo run -- tarjeta 3 1 Principal 1200.00 28
cargo run -- real 3 2027-02 5.00
cargo run -- gastos 3
cargo run -- real 3 2027-02 borrar
cargo run -- catalogo
unset FINANZAS_DIR
```

En **Inicio → Tarjetas por pagar**, selecciona el mes, escribe el importe del portal bancario en **Real (USD)** y pulsa **Guardar**. La diferencia es el importe real menos los pagos registrados de esa tarjeta en el mes, sin pendientes. Un valor positivo indica que el banco reporta más. Puedes guardar cero o vaciar el campo y guardar para quitar el dato. Esta comparación no modifica transacciones, saldos ni cupos.

En **Bancos**, al crear o editar cada tarjeta, puedes indicar su día máximo de pago del 1 al 31. Si el mes es más corto, se usa su último día. Las fechas específicas guardadas en Inicio tienen prioridad. Vacía la fecha del mes y guarda para volver al día habitual de la tarjeta. En la CLI, `tarjeta nueva 1 Principal 1000 15 24` configura el corte el 15 y el pago el 24. Usa `tarjeta 3 1 Principal 1000 15 -` para quitar el día de pago.

Inicio muestra los bancos con saldo positivo por cancelar. Cada tarjeta usa el importe real del mes o, si falta, los gastos registrados como pagados. Introduce la fecha máxima indicada en el estado de cuenta y pulsa **Guardar**. Marcar **Cancelado** guarda toda la fila y retira la tarjeta de pendientes. Activa **Mostrar también canceladas y sin saldo** para corregir el registro o desmarcar el pago. En la CLI, `pago-tarjeta 3 2027-02 1 2027-03-10` marca la tarjeta 3 como cancelada para febrero con vencimiento el 10 de marzo. Usa 0 para reabrir y `-` para dejar el vencimiento vacío.

## Feriados de Ecuador

En **Feriados → Añadir feriado**, escribe el nombre, la descripción y las fechas de inicio y fin. Ambos días están incluidos. Para un solo día, conserva la fecha final que propone el formulario. Desde **Editar** puedes corregir o eliminar el registro. El calendario se llena manualmente y admite fechas sin mes contable.

En la CLI usa `cargo run -- feriados` para listar y `cargo run -- feriado nuevo "Nombre" "Descripción" AAAA-MM-DD AAAA-MM-DD` para crear. Sustituye `nuevo` por el ID para editar o usa `cargo run -- feriado eliminar ID`.

## Cómo se interpreta el libro

- El importador usa los valores guardados en el XLSX. Recalcula y guarda el libro antes de importar si editaste fórmulas. No sobrescribe TSV existentes ni sincroniza cambios de vuelta a Excel.
- Las hojas de gasto mensual y plantilla aportan el período de G1, el presupuesto de B1 y los movimientos desde la fila 5 hasta TOTAL. Se conserva la fecha real aunque pertenezca a otro mes. Se omiten filas sin importe. El total de G ya incluye los ajustes aplicados en la hoja. Se redondea cada movimiento al centavo.
- Los ingresos corresponden a sueldo y bono de Ahorros. Los gastos pagados de Casa se muestran por separado. El saldo es ingreso menos gastos pagados menos Casa pagada. Los pendientes aún no se descuentan. El presupuesto solo cubre gastos distintos de Casa.
- La hoja de enero de 2027 es una plantilla de pendientes. No se suman las demás hojas de planificación ni los subtotales para evitar duplicaciones.

## Desarrollo

[Plan y tickets](docs/superpowers/plans/2026-12-22-finanzas.md) · [Gantt local](web/gantt.html) · [Gantt con servidor](http://127.0.0.1:8788/gantt)

Abre el HTML local en un navegador conservando el directorio progress junto a web. Lee cada dos segundos los hitos que cada agente registra con `scripts/avance F5 80 "Descripción"`. El porcentaje global es la media de cinco tickets. Las barras representan la duración real desde el primer registro hasta el cierre o la hora actual. Los datos son manuales y no dependen de una conexión a Codex.

```sh
./scripts/lint
cargo test
python3 -m unittest discover -s scripts
cargo run -- vista
node scripts/check_ui.cjs
node scripts/check_view.cjs
```

El lint verifica formato y Clippy sin advertencias, además de la sintaxis de JavaScript, Python y shell. Las reglas de Cargo rechazan resultados obligatorios ignorados, operaciones inseguras implícitas en funciones inseguras y macros de depuración o código incompleto. Con Docker instalado también valida Compose y ejecuta `docker build --check .` con Buildx.

La última prueba usa Node 20+ y una vista con datos. Simula el DOM para verificar los filtros y la lectura de hitos. La prueba opcional del libro de referencia requiere definir `FINANZAS_TEST_XLSX` con su ruta local.

## Notas originales de producto

La primera versión cubre la gestión mensual. Quedan para futuras entregas la lectura de correos bancarios, desglose de IVA y detección de compras en el exterior.

1. Tener una plantilla base de donde copiar cada mes
2. Esta plantilla base tendra,
    fecha, gastado, nombre, categoria, transaccion, iva, total, metodo de pago, tarjeta, notas

3. Tendra un menu de tarjetas, metodos de pago, categorias, bancos (fecha de corte, fecha maxima de pago, cupo maximo, con su logo)
4. Un pago poder diferirlo (split un gasto en determinados meses), y que este gasto sea llevado al proximo mes
5. Gastos posibles
6. Tener un boton donde agregar un gasto, y debe poder aceptar texto. Donde este texto sera de un mail (pacifico, bolivariano)




EXTRAS
entendera que es una compra en el exterior

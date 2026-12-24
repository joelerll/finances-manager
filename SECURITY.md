# Seguridad de Finanzas

Se mantienen las correcciones en la rama principal. Antes de compartir un repositorio o desplegar Pages, sigue la [guía de publicación](docs/SEGURIDAD.md).

## Informar de un problema

Usa **Security → Advisories → Report a vulnerability** en el repositorio de GitHub. Si el botón falta, solicita que se active el canal privado sin publicar detalles técnicos. Indica la versión, el modo de ejecución, el impacto y los pasos observados con datos ficticios. Omite correos bancarios, archivos financieros, contraseñas, identificadores y capturas reales.

## Dónde quedan los datos

- **CLI, web local y Docker** guardan SQLite en disco sin cifrar. Protege el directorio con permisos de usuario y cifrado de disco. Mantén el servidor de uso personal en la interfaz local. Carece de autenticación para exponerlo a Internet.
- **Pages** guarda la base en IndexedDB. El cifrado es opcional. Cuando está activo, la contraseña permite abrir la base y las copias nuevas. Se conserva la clave en memoria mientras la pestaña está desbloqueada. Bloquear recarga esa pestaña. El nombre, el icono y la paleta permanecen en localStorage sin cifrar.
- **Privacidad del navegador**. Dedica un origen a Finanzas. Otras aplicaciones del mismo origen pueden acceder al almacenamiento aunque estén en otra ruta. El cifrado en reposo no protege de código malicioso mientras usas la aplicación, de extensiones con acceso ni de un dispositivo comprometido.
- **Copias**. Los libros, exportaciones SQLite, vistas HTML, archivos de migración y respaldos previos siguen siendo privados. El cifrado no borra versiones anteriores de forma segura. Guarda una copia protegida fuera del repositorio, verifica su restauración y conserva la contraseña por separado. Importa solo archivos propios de confianza.
- **Red**. Los distintivos bancarios se dibujan localmente. Al abrir un enlace de gastos futuros visitas el sitio indicado. El alojamiento web recibe las solicitudes de los archivos de la aplicación. La aplicación estática no sincroniza tus movimientos con GitHub.

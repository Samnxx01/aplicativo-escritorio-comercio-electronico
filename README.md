# Server Desktop

Cliente de escritorio de MABS para Windows desarrollado con Tauri 2, Rust, React 19, TypeScript y Vite. La versión 0.1.0 está en integración con QA y requiere conexión a Internet.

**Estado de la migración.** La aplicación consulta el catálogo real de Azure y muestra las páginas web de QA. La navegación y el acceso se realizan en la misma ventana con la interfaz original de MABS. La asignación por establecimiento y la operación sin conexión siguen pendientes. Esta versión es para pruebas.

## Ejecutar en Windows

Se necesitan Node.js y npm (entorno probado con Node 22.23), Rust estable con Cargo y soporte para la edición 2024, las herramientas de C++ de Visual Studio con Windows SDK y Microsoft Edge WebView2 Runtime.

Desde la raíz del proyecto en PowerShell, instala las dependencias en el primer uso y abre el escritorio.

```powershell
npm.cmd ci

npm.cmd run tauri dev
```

Tauri inicia Vite en el puerto 1420. Ejecutar solo `npm.cmd run dev` abre el frontend sin los comandos nativos. El lanzador de npm busca Cargo en PATH y después en CARGO_HOME/bin o en ~/.cargo/bin. No modifica el entorno global. Para ejecutar cargo directamente si PowerShell no lo encuentra, abre otra terminal o añade su carpeta a la sesión con `$env:Path = "$HOME\.cargo\bin;$env:Path"`.

### Configuración de Azure

| Servicio | Dirección | Uso |
| --- | --- | --- |
| API | https://api-azure.mabsbygabs.com/api | El cliente Rust lee el catálogo y comprueba la disponibilidad del acceso. |
| Frontend | https://qa-azure.mabsbygabs.com | Vistas públicas e inicio de sesión. |
| Documentación | https://api-azure.mabsbygabs.com/api-docs/ | Swagger tiene autenticación independiente. |

La compilación incluye la dirección del catálogo de Azure desde [qa-api.txt](src-tauri/config/qa-api.txt). Un equipo nuevo no necesita variables de entorno. Si existe MABS_API_BASE_URL, tiene prioridad. Para probar otro destino temporalmente, asígnalo en PowerShell antes de arrancar.

```powershell
$env:MABS_API_BASE_URL = "https://api-azure.mabsbygabs.com/api"
```

Incluye el prefijo `/api` una sola vez. El transporte exige HTTPS salvo para loopback en depuración. No incluyas credenciales, parámetros de consulta ni fragmentos en la dirección.

Cambiar esta variable solo afecta a las solicitudes nativas. Las páginas de QA usan su propia configuración web. El origen de QA se valida en [el servicio de navegación](src-tauri/src/modules/navigation/services.rs).

## Uso y comprobación manual

1. En **Inicio**, verifica que aparezcan las rutas habilitadas por el catálogo. En QA se comprobaron Inicio, Contacto, Productos, Quiénes somos y Modelo de negocio. La lista puede cambiar según el servidor.
2. Si falla la consulta inicial, revisa el diagnóstico de conexión y pulsa **Reintentar**. Si la consulta funciona, la aplicación abre directamente la página de QA.
3. Pulsa **Ingresar** en el menú de MABS. Usa una cuenta de pruebas de la aplicación. Cerrar la ventana no equivale a cerrar sesión. Usa el cierre de sesión del sitio.
4. Para validar el acceso privado, comprueba el menú por rol, la caducidad, la revocación y el aislamiento entre establecimientos con cuentas de QA autorizadas. Estas comprobaciones siguen pendientes. Evita operaciones de escritura en producción.

### Estado de la gobernanza

La disponibilidad del catálogo es independiente de la autorización del establecimiento. El adaptador actual `PendingGovernance` devuelve una asignación pendiente porque todavía no hay un contrato integrado que entregue la política efectiva al escritorio. El panel provisional está oculto. La disponibilidad del portal no activa ningún modo.

| Modalidad prevista | Validación implementada en Rust | Integración pendiente |
| --- | --- | --- |
| A · `CLOUD` | Coincidencia de tenant y establecimiento con la asignación, API configurada y ausencia de una dirección LAN. | Recibir la política autorizada y aplicarla a los servicios empresariales. |
| D · `HYBRID_LAN` | Mismo alcance y destino HTTPS con IPv4 privada literal. Se rechaza una dirección ausente o inválida. | Servidor LAN autorizado, certificados, conectividad, persistencia y sincronización. |

La restricción a IPv4 privada es provisional del cliente. No hay selección manual ni cambio automático de LAN a nube. El catálogo público siempre se consulta en la API configurada. La validación del destino se prueba con datos simulados y aún no enruta operaciones comerciales.

## Pruebas y compilación

Desde la raíz del proyecto, con el entorno configurado, ejecuta las comprobaciones y genera un ejecutable de depuración con el frontend local integrado. Cierra las ventanas de Server Desktop antes de reemplazar el ejecutable en Windows.

```powershell
npm.cmd run build
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --manifest-path src-tauri/Cargo.toml --locked --features tauri/custom-protocol --lib
cargo build --manifest-path src-tauri/Cargo.toml --locked --features tauri/custom-protocol
.\src-tauri\target\debug\software-escritorio.exe
```

Las nueve pruebas unitarias de Rust cubren filtrado de rutas, selección de inicio y origen de navegación, estados de gobernanza, aislamiento y validación de destinos. El build web verifica TypeScript y genera `dist/`. Puedes añadir `--offline` a los comandos de Cargo de prueba y compilación cuando las dependencias estén en caché. Esto no habilita el uso de la aplicación sin conexión.

Para preparar paquetes de distribución, usa `npm.cmd run tauri build`. La salida habitual está en `src-tauri/target/release/bundle/`. La instalación en un equipo limpio, la firma y las actualizaciones siguen sin validarse.

### Paquetes Windows de QA

Elige un único instalador. El EXE de NSIS instala por usuario. El MSI de WiX permite probar el flujo de Windows Installer. Ambos requieren Internet para consultar el catálogo y cargar el portal. El identificador de la aplicación es `com.mabsbygabs.desktop.qa`. Las versiones anteriores con identificador `pixel` pueden conservar su propio perfil de WebView2. No copies tokens entre perfiles.

Tras compilar, ejecuta `./scripts/verify-installers.ps1` en PowerShell. Comprueba el nombre, versión en el nombre y cabecera de cada paquete y crea `SHA256SUMS.txt` en el directorio bundle. Las sumas sirven para detectar cambios respecto de una copia conocida. No sustituyen la firma de código.

El [flujo de Windows](.github/workflows/windows-qa.yml) prepara las comprobaciones de compilación y pruebas en solicitudes de cambio. La ejecución manual añade empaquetado y guarda los artefactos durante siete días en GitHub Actions. No publica releases. Queda pendiente validar el flujo en un runner de GitHub.

## Arquitectura y seguridad

- React llama al [cliente IPC](src/infrastructure/tauri/ipc.ts). Los comandos registrados son `public_routes`, `connection_status`, `open_home` y `desktop_status`.
- [Navegación](src-tauri/src/modules/navigation/) separa comandos, servicios, interfaces y repositorio. El [transporte HTTP](src-tauri/src/infrastructure/http.rs) reutiliza el cliente, limita tiempos y tamaño de respuesta y rechaza redirecciones.
- El catálogo se obtiene con `GET /api/seguridad/rutas/listarRutas/public`. El escritorio abre /public/render/home si está visible o la primera página pública compatible del menú. La vista web principal navega directamente al origen QA, sin iframe ni menú adicional. No se concedieron permisos IPC al sitio remoto.
- [Gobernanza](src-tauri/src/modules/governance/) valida el alcance antes de aceptar una configuración. El backend conserva la autoridad sobre permisos y reglas de negocio. El escritorio no se conecta directamente a MongoDB.
- No guardes contraseñas de Swagger, tokens, certificados ni claves privadas en el repositorio. La sesión web queda a cargo del frontend de QA. No se ha integrado una sesión nativa compartida con Rust.

## Resolución de problemas

| Síntoma | Qué comprobar |
| --- | --- |
| El catálogo apunta a localhost | Revisa `$env:MABS_API_BASE_URL` en la terminal desde la que iniciaste la aplicación. Reinicia el proceso tras cambiarla. |
| El catálogo responde pero la vista está vacía | Verifica el acceso a QA y el origen permitido por Tauri. La API y las vistas son servicios diferentes. |
| No aparece el acceso | Revisa que el sitio de QA esté disponible y muestre Ingresar. |
| Se sigue viendo una versión anterior | Ejecuta el build web y recompila el ejecutable. El build de Vite por sí solo no actualiza el EXE. |

## Documentación técnica

[Arquitectura](docs/architecture.md) · [Diagnóstico del backend](docs/backend-integration.md) · [Contratos verificados y pendientes](docs/api-contracts.md) · [Inventario estático de rutas](docs/endpoints.csv)

El inventario es una referencia de código. No garantiza que todas las rutas estén desplegadas o autorizadas. Para regenerarlo, ejecuta `node scripts/inventario.mjs "C:\Users\User\Desktop\software-mabs\server-mabs"` con el repositorio del backend disponible en lectura.




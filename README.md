# Server Desktop

Cliente de escritorio de MABS para Windows desarrollado con Tauri 2, Rust, React 19, TypeScript y Vite. La versión 0.3.5 está en integración con QA y requiere conexión a Internet.

**Estado de la migración.** La aplicación consulta el catálogo real de Azure y muestra las páginas web de QA. Tras validar la sesión, Módulos CLOUD muestra las 14 consultas nativas. Los formularios web dependen del menú personal. Las operaciones usan los formularios de QA en la ventana principal. Queda pendiente validar el recorrido por rol y establecimiento.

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
| API | API_BASE_URL | El cliente Rust lee el catálogo y comprueba la disponibilidad del acceso. |
| Frontend | FRONTEND_URL | Vistas públicas e inicio de sesión. |
| Documentación | Origen de API_BASE_URL seguido de /api-docs/ | Swagger tiene autenticación independiente. |

Las conexiones se configuran en [.env](.env), incluido en Git y reservado para la configuración pública. Cargo lee el archivo al compilar y [env.rs](src-tauri/src/infrastructure/env.rs) expone las constantes. API_BASE_URL apunta a la API directa, FRONTEND_URL al portal y API_PROXY_URL al mismo portal seguido de /api. Usa valores sin comillas ni barra final, HTTPS y un subdominio de TRUSTED_DOMAIN (dominio base sin protocolo ni ruta). No incluyas credenciales. Tras modificarlo, recompila la aplicación. El instalador no requiere un archivo .env externo.

## Recuperación al iniciar

El cliente Rust lee el catálogo y comprueba mediante GET que la página de entrada de QA responde con HTTP 200 y contenido HTML antes de navegar. Esta comprobación no inicia una sesión ni garantiza la carga posterior de todos los recursos de la web.

El iniciador React distingue fallos de API y portal. Si hay un error de red o una respuesta 502, 503 o 504 sin Retry-After, repite el arranque después de 2 y 5 segundos. Ante un rechazo, un límite de solicitudes o una configuración inválida, espera una acción manual. El diagnóstico de API solo se ejecuta al solicitarlo. No se repiten operaciones comerciales ni se almacenan datos de la sesión. La pérdida de conexión después de abrir el portal queda a cargo de la web.

## Uso y comprobación manual

1. En **Inicio**, verifica que aparezcan las rutas habilitadas por el catálogo. En QA se comprobaron Inicio, Contacto, Productos, Quiénes somos y Modelo de negocio. La lista puede cambiar según el servidor.
2. Si falla la consulta inicial, revisa el diagnóstico de conexión y pulsa **Reintentar**. Si la consulta funciona, la aplicación abre directamente la página de QA.
3. Pulsa **Ingresar** en el menú de MABS. Usa una cuenta de pruebas de la aplicación. Cerrar la ventana no equivale a cerrar sesión. Usa el cierre de sesión del sitio.
4. Entra al panel privado de administración y abre **Módulos CLOUD**. La barra con **Probar impresora** y el atajo Ctrl+Shift+L requieren ruta administrativa y sesión autorizada. Incluso la copia de Productos requiere conexión para validar la sesión. Consulta el [alcance por módulo](docs/enterprise-modules.md).
5. Para validar el acceso privado, comprueba el menú por rol, la caducidad, la revocación y el aislamiento entre establecimientos con cuentas de QA autorizadas. Estas comprobaciones siguen pendientes. Evita operaciones de escritura en producción.

### Operación CLOUD

Usa **Operaciones** para buscar una página autorizada por nombre o grupo. Guarda los cambios en curso antes de abrir otra página en la ventana principal. El servidor decide los permisos y las acciones de cada formulario. Usa **Actualizar permisos** para recargar el menú de tu cuenta. Antes de cada lectura Rust revalida la sesión y el menú. Si hay una vista asociada, exige GET en mis-acciones. Sin vista asociada, la consulta en línea usa el endpoint fijo del módulo y la API comprueba los permisos con la sesión. Productos usa el catálogo público y Usuarios y permisos muestra el menú personal. La copia local de Productos y los documentos de ventas y DIAN siguen requiriendo la vista correspondiente.

En Productos puedes exportar los resultados filtrados del catálogo público a Excel y PDF. Actualiza el catálogo antes de utilizar la nueva copia local. En caso de error, despliega **Diagnóstico de la ventana** en Módulos CLOUD.\n\nEn Productos, el buscador admite lectores en modo teclado con Intro. Si se pierde la red, Módulos CLOUD oculta los datos y revalida el acceso al recuperarla. Consulta los [detalles de conexión y escaneo](docs/enterprise-modules.md).\n\n### Validación de la sesión

En **Kardex**, consulta un lote y pulsa **Imprimir lote**. Se imprimen solo las filas filtradas de ese lote en el orden visible. Si cambian los movimientos durante la comprobación, actualiza la consulta. Para el corte de papel en una térmica compatible, activa el corte al final del trabajo en el controlador de Windows.

En Módulos CLOUD → Operaciones → Comprobar lecturas CLOUD se revisan los 14 módulos y se consulta el primer lote de los que tienen lectura autorizada. Si aparece «Lectura de la vista sin confirmar», se omite la consulta por falta de autorización GET. Si caduca la sesión, vuelve al portal y accede de nuevo. El backend revisado carece de un contrato de renovación automática de JWT.

### Impresión en Windows

En Facturación DIAN selecciona una factura aceptada y pulsa **Abrir PDF para imprimir**. En Ventas selecciona una venta completada y pulsa **Imprimir copia POS** para obtener una copia informativa. El corte de papel depende del controlador de Windows.

Abre **Probar impresora** en el menú nativo para verificar un rollo de 58 u 80 mm. Elige el mismo ancho en el controlador, escala del 100 %, márgenes mínimos y desactiva encabezados y pies. La regla debe medir 48 o 72 mm respectivamente. La muestra no usa datos de ventas. Para comprobar el corte, imprime dos muestras como trabajos separados y verifica que cada una se separe tras «SIN VALOR COMERCIAL». El diálogo de Windows y las impresoras virtuales no confirman el corte físico.

Las ventanas de documentos de QA permiten abrir las vistas de impresión que genera MABS. Consulta el [alcance y las pruebas pendientes](docs/enterprise-modules.md).

## Pruebas y compilación

Desde la raíz del proyecto, con el entorno configurado, ejecuta las comprobaciones y genera un ejecutable de depuración con el frontend local integrado. Cierra las ventanas de Server Desktop antes de reemplazar el ejecutable en Windows.

```powershell
npm.cmd test
npm.cmd run build
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --manifest-path src-tauri/Cargo.toml --locked --features tauri/custom-protocol --lib
cargo build --manifest-path src-tauri/Cargo.toml --locked --features tauri/custom-protocol
.\src-tauri\target\debug\software-escritorio.exe
```

Las pruebas unitarias de Rust cubren filtrado de rutas, selección de inicio y origen de navegación, rutas de operaciones, aislamiento y validación de destinos. Las pruebas de TypeScript ejecutadas con Node 22.23 verifican los intervalos, los errores que no se deben repetir y los mensajes de diagnóstico. El build web verifica TypeScript y genera `dist/`. Puedes añadir `--offline` a los comandos de Cargo de prueba y compilación cuando las dependencias estén en caché. Esto no habilita el uso de la aplicación sin conexión.

Para preparar paquetes de distribución, usa `npm.cmd run tauri build`. La salida habitual está en `src-tauri/target/release/bundle/`. La instalación en un equipo limpio, la firma y las actualizaciones siguen sin validarse.

### Paquetes Windows de QA

Elige un único instalador. El EXE de NSIS instala por usuario. El MSI de WiX permite probar el flujo de Windows Installer. Ambos requieren Internet para consultar el catálogo y cargar el portal. El identificador de la aplicación es `com.mabsbygabs.desktop.qa`. Las versiones anteriores con identificador `pixel` pueden conservar su propio perfil de WebView2. No copies tokens entre perfiles.

Desde 0.3.3, los instaladores EXE y MSI ejecutan un asistente Rust antes de instalar o desinstalar. Guarda el trabajo pendiente. En la sesión de Windows que inicia el proceso, el asistente identifica las instancias de software-escritorio.exe por su ruta de instalación, solicita el cierre de ventanas y espera hasta ocho segundos. Si persisten, intenta forzar su salida. La aplicación también sale al destruir su ventana principal. No se cierran globalmente los procesos de WebView2. Windows puede impedir el cierre si la aplicación se ejecuta con más privilegios o en otra sesión.

En el EXE 0.3.5 elige **No desinstalar** para actualizar sobre la instalación existente. Se comprueba directamente si Windows permite reemplazar o eliminar el archivo sin solicitar el cierre de servicios ajenos. Si hay un bloqueo real, se ofrece reintentar o cancelar. El desinstalador de una versión previa conserva su comportamiento. Para la primera actualización desde esa versión, cierra las ventanas abiertas y utiliza el mismo tipo de paquete que instalaste. La prueba de aislamiento se ejecuta tras compilar en Windows desde src-tauri con `rustc --edition=2024 --test installer/check_close.rs -o target/installer/check.exe` y `.\target\installer\check.exe`.

Tras compilar, ejecuta `./scripts/verify-installers.ps1` en PowerShell. Comprueba el nombre, versión en el nombre y cabecera de cada paquete y crea `SHA256SUMS.txt` en el directorio bundle. Las sumas sirven para detectar cambios respecto de una copia conocida. No sustituyen la firma de código.

El [flujo de Windows](.github/workflows/windows-qa.yml) prepara las comprobaciones de compilación y pruebas en solicitudes de cambio. La ejecución manual añade empaquetado y guarda los artefactos durante siete días en GitHub Actions. No publica releases. Queda pendiente validar el flujo en un runner de GitHub.

## Reparto entre Rust y TypeScript

- Rust implementa la integración con Windows y Tauri, el transporte HTTP y las validaciones de destino. Almacena el catálogo público en SQLite.
- React y TypeScript implementan la interfaz local de arranque, el diagnóstico y los reintentos. Las vistas de negocio proceden del sitio de QA y aún requieren Internet.
- El backend sigue siendo la autoridad sobre el tenant, permisos y reglas de negocio. El frontend no puede activar un modo operativo.

## Arquitectura y seguridad

- React llama al [cliente IPC](src/infrastructure/tauri/ipc.ts). Los comandos registrados son `public_routes`, `connection_status`, `open_home`, `open_operation`, `business_access` y `business_query`, `focus_portal`, `invoice_preview` y `sale_ticket`.
- [Navegación](src-tauri/src/modules/navigation/) separa comandos, servicios, interfaces y repositorio. El [transporte HTTP](src-tauri/src/infrastructure/http.rs) reutiliza el cliente, limita tiempos y tamaño de respuesta y rechaza redirecciones.
- El catálogo se obtiene con `GET /api/seguridad/rutas/listarRutas/public`. El escritorio abre /public/render/home si está visible o la primera página pública compatible del menú. La vista web principal navega directamente al origen QA, sin iframe. En las páginas públicas no se muestra la barra nativa. No se concedieron permisos IPC al sitio remoto.
- El backend conserva la autoridad sobre permisos y reglas de negocio. El escritorio no se conecta directamente a MongoDB.
- No guardes contraseñas de Swagger, tokens, certificados ni claves privadas en el repositorio. La sesión web queda a cargo del frontend de QA. Rust reutiliza la cookie segura HttpOnly para validar el acceso y consultar la API.

## Resolución de problemas

| Síntoma | Qué comprobar |
| --- | --- |
| El catálogo responde pero la vista está vacía | Verifica el acceso a QA y el origen permitido por Tauri. La API y las vistas son servicios diferentes. |
| No aparece el acceso | Verifica que estés en /admin o un subdirectorio y que la sesión tenga fuente roles o rolesGlobales. Los roles corporativos no tienen este menú. |
| Se sigue viendo una versión anterior | Ejecuta el build web y recompila el ejecutable. El build de Vite por sí solo no actualiza el EXE. |

## Documentación técnica

[Arquitectura](docs/architecture.md) · [Diagnóstico del backend](docs/backend-integration.md) · [Contratos verificados y pendientes](docs/api-contracts.md) · [Inventario estático de rutas](docs/endpoints.csv)

El inventario es una referencia de código. No garantiza que todas las rutas estén desplegadas o autorizadas. Para regenerarlo, ejecuta `node scripts/inventario.mjs "C:\Users\User\Desktop\software-mabs\server-mabs"` con el repositorio del backend disponible en lectura.

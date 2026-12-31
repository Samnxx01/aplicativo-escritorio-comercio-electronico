# Módulos CLOUD de QA

Pulsa **Ingresar**, inicia sesión y entra a una ruta de administración del portal. **Módulos CLOUD** y **Probar impresora** solo aparecen en `/admin` y sus subrutas con una sesión administrativa validada. Volver a una página pública retira la barra y cierra las ventanas privadas. Las cuentas de fuente rolesCorporativos no reciben estos accesos, aunque el nombre del rol contenga «admin».

Rust exige una respuesta válida de GET /api/registro/sesion/actual antes de crear o enfocar la ventana y antes de leer cualquier módulo. Comprueba el usuario activo, el alcance de tenant y la cancelación de herencia. Reutiliza la cookie segura HttpOnly mabs_sess y sus fragmentos en Azure o el proxy QA. Si el transporte nativo no dispone de esa cookie, la ventana de QA realiza las lecturas en su propio origen mediante la sesión web, clásica o por cookie. Se vuelve a comprobar el usuario y el tenant al finalizar. El contrato verificado permite validar la sesión, sin emitir otro JWT. Al caducar, usa Volver al portal e Ingresa nuevamente. Los datos de acceso no se pasan a React.

Al perder foco se limpia la vista. Al recuperarlo se vuelve a validar. Tras dos minutos de visualización se requiere revalidar. Un 401 bloquea la vista y un 403 impide leer el recurso. La pantalla Operaciones recibe el árbol de seguridad/rutas/mi-sidebar. Si faltan componentes en entradas identificadas, el escritorio consulta seguridad/rutas/listarRutas/arbol/admin para completar únicamente las entradas del menú personal que coincidan por identificador (_id o iud) y ruta. Cada apertura revalida la sesión y la pertenencia de la ruta al menú. Se admiten rutas internas estáticas con componente, sin parámetros. React y Rust usan [components.json](../src/modules/business/components.json) para relacionar las consultas con componentes del menú. El servidor evalúa el JWT en mis-acciones para cada ruta empresarial por separado. Solo se acepta GET para la ruta exacta registrada. La barra lateral muestra 14 consultas una vez validada la sesión. Si el menú personal tiene entradas pero falta un componente, la lectura nativa en línea se solicita al endpoint fijo del módulo, que evalúa la sesión. Una denegación de vista bloquea esa lectura. El menú vacío bloquea las consultas. La copia local exige una vista asociada. Los alias de LayoutRoutes.tsx del portal, incluidos InventarioKardex, KardexInventario e InventarioMovimientosTab, se registran en el mismo archivo compartido. Al actualizar el router, verifica las equivalencias con las pruebas de Rust y TypeScript. Cambiar una etiqueta no habilita consultas. Usa **Actualizar permisos** para volver a obtener el menú. El servidor aplica sus reglas por endpoint. El catálogo de productos procede de un recurso público.

## Operaciones y consultas

En Operaciones, busca por grupo o nombre y pulsa el formulario. El escritorio navega en la ventana principal de QA. Guarda antes los cambios pendientes. Al volver se recarga el menú. Las rutas sin correspondencia con una consulta siguen disponibles como formularios si cumplen los requisitos de navegación. Una ruta visible no garantiza que estén habilitadas todas las acciones.

## Conexión y lectura de códigos

Si Windows indica que se perdió la conexión, la ventana de módulos borra las filas, el detalle, los recuentos temporales y el menú. Al volver la red con la ventana activa se consultan de nuevo la sesión y el menú. Si la ventana está en segundo plano, se espera a que recupere el foco. No se restaura la consulta anterior.

Ante fallos transitorios de red o errores 502, 503 o 504 sin Retry-After, las lecturas de módulos y permisos admiten dos reintentos, a los 2 y 5 segundos de cada fallo. Los rechazos de autenticación, permisos y límites de solicitudes requieren intervención. Abrir formularios, guardar ventas y enviar operaciones quedan fuera del mecanismo de reintentos.

En Productos, enfoca el buscador y escanea con un lector en modo teclado que envíe Intro al final. También puedes escribir un SKU o código de barras y pulsar Intro. La búsqueda exacta distingue mayúsculas y ceros iniciales. Solo abre el detalle cuando identifica una fila única del catálogo cargado. No añade artículos a una venta. Queda pendiente verificarlo con el dispositivo físico.

## Exportar productos

Selecciona Excel o PDF en Productos. El archivo incluye todas las filas filtradas del lote cargado en el orden mostrado, con la fecha de consulta y el origen. El escritorio vuelve a comprobar la sesión y el acceso a Productos antes de solicitar la descarga a WebView2. Los módulos privados conservan las opciones de exportación del formulario web. La ubicación final de los archivos depende de la configuración de WebView2.

El catálogo se consulta sin enviar la cookie después de verificar el menú. Actualiza Productos una vez para disponer de una copia pública con la nueva clave de caché. Las copias anteriores quedan fuera de las consultas y exportaciones.

## Documentos e impresión

La ventana principal acepta ventanas emergentes de documentos con URL blob del origen exacto de QA e identificador UUID. WebView2 comparte el entorno del portal para resolver el documento. La vista secundaria solo admite su propio documento y la página vacía de arranque. Se bloquean ventanas anidadas. Al cerrar la ventana principal se cierran las vistas auxiliares. Cierra las vistas de documentos antes de cambiar de usuario, pues no se invalidan automáticamente al cerrar la sesión web.

En Kardex, **Imprimir lote** vuelve a leer los movimientos con la sesión actual. Si el lote cambió, está truncado o no hay coincidencias, se cancela la impresión. Se conserva el filtro y el orden del lote visible.

El frontend de referencia usa este flujo para Kardex, entradas de inventario y la representación PDF de la factura electrónica. La aplicación web conserva la generación, autorización e impresión automática cuando corresponde. En Facturación DIAN, abre una fila aceptada y pulsa **Abrir PDF para imprimir**. Se vuelve a consultar el lote y se exige una única factura aceptada con ese número y fecha. El PDF de invoices/{id}/representacion-grafica debe tener tipo PDF y las marcas de inicio y final válidas. Usa el diálogo de impresión del visor. No se emiten ni transmiten facturas nuevas.

**Probar impresora** genera una muestra local sin datos empresariales. Se comprobaron en Edge dos hojas simuladas de 115 mm de largo, una por ancho, con áreas de 48 y 72 mm. Falta validar papel, márgenes, corte y controlador físicos. En Ventas, selecciona una venta completada y usa **Imprimir copia POS** para una copia informativa. El corte depende del controlador y la impresora.

En POS Mostrador, el formulario de la web ya maneja lectores en modo teclado con Intro. Verificarlo en un turno de pruebas autorizado antes de operar.

## Diagnóstico

Cuando se produce un fallo en Módulos CLOUD, despliega Diagnóstico de la ventana. El historial en memoria conserva hasta diez códigos y horas UTC. Se puede borrar manualmente y desaparece al cerrar la ventana. No incluye credenciales, URLs ni filas. El fallo de descarga posterior a entregar el archivo a WebView2 no se registra.

## Alcance de lectura

Todas las rutas son GET relativas a /api/. El buscador y el orden operan sobre el lote cargado.

| Módulo | Ruta | Alcance |
| --- | --- | --- |
| Productos | productos/catalogo | Catálogo público y copia SQLite por origen |
| Usuarios y permisos | seguridad/rutas/mi-sidebar | Menú de la sesión actual |
| Inventario | inventario/reportes/stock-actual | Stock por bodega y comparación temporal |
| Kardex | inventario/kardex | Movimientos |
| Bodegas | inventario/bodegas | Listado |
| Compras | inventario/compras/ordenes | Órdenes |
| Ventas | pos/ventas | Historial |
| POS | pos/cajas | Cajas registradas |
| Caja y arqueos | pos/turnos | Turnos y comparación temporal con el recuento registrado |
| Clientes | terceros/admin | Directorio que puede incluir otros terceros |
| Proveedores | inventario/compras/proveedores | Listado |
| Contabilidad | contabilidad/entidades | Entidades |
| Facturación DIAN | dian/trazabilidad/facturas | Trazabilidad |
| Reportes | inventario/reportes/alertas-stock-minimo | Alertas de mínimos |

Solo se guarda el catálogo público en public.sqlite3. Leer la copia requiere validar la sesión en línea. Los resultados privados y recuentos se mantienen en memoria. Las acciones de escritura se realizan desde las páginas web de QA disponibles para el usuario. El escritorio no emite documentos fiscales por su cuenta. No se conserva una cola de operaciones. La aplicación requiere conexión.

## Comprobaciones de acceso

En la API de Azure y el proxy QA, las solicitudes sin credenciales devolvieron 401 en registro/sesion/actual y 403 en seguridad/rutas/mi-sidebar. Estas respuestas solo verifican el rechazo anónimo.

## Diagnóstico de QA del 30 de diciembre de 2026

La sesión de prueba devolvió 26 entradas personales y 23 rutas navegables privadas. Hubo lecturas con registros en Clientes y DIAN. Se abrió una vista previa de PDF aceptado en WebView2. Las otras doce consultas, incluida Kardex, no tenían componente asociado en el menú recibido. Una entrada ausente no equivale a un rechazo HTTP del recurso.

En Operaciones, despliega **Comprobar lecturas CLOUD** para comprobar los 14 módulos. Cuando existe una vista asociada y falta confirmación de GET (READ_UNCONFIRMED), se omite la lectura. DENIED durante la consulta señala un rechazo al revalidar o al solicitar el recurso. En desarrollo, el ejecutable de depuración acepta --check-cloud y espera hasta dos minutos para que el operador entre al panel administrativo. Muestra únicamente estados en consola y sale. Si hay acceso a DIAN, consulta también la representación de la primera factura aceptada del primer lote. Agregar --preview-dian abre la vista previa temporal. El diagnóstico no envía trabajos de impresión.

## Consultas nativas de la versión 0.3.2

Con el nuevo flujo de lectura, QA devolvió registros en Productos, Usuarios y permisos (menú propio), Inventario, Kardex y Bodegas. El diagnóstico se detuvo al perder la sesión. Falta repetir las otras nueve lecturas con la misma compilación, incluidas Clientes y DIAN, que tenían validación previa. La consulta de Kardex no prueba la impresión física.

## Pruebas pendientes en QA

Comprobar con cuentas autorizadas que el menú bloquea el acceso sin sesión, que un usuario activo puede consultar sus recursos y que un perfil restringido recibe el rechazo correspondiente. Probar cambio de establecimiento, cierre de sesión, expiración y revocación. Verificar cada respuesta con el despliegue de QA antes de distribuir.

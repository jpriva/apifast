# 9. UI y UX

La interfaz se construye con egui (eframe). El objetivo es que resulte familiar a quien viene de Postman, Bruno o Yaak y que se pueda manejar por completo con el teclado.

## Principios

1. **Enviar es lo primero.** Abrir la aplicación, escribir una URL y pulsar `Ctrl+Enter` debe funcionar sin crear nada antes.
2. **Lo que ves es lo que se envía.** Las variables muestran su valor resuelto y su origen al pasar el cursor.
3. **Nada se pierde.** Los cambios sin guardar sobreviven al cierre; las pestañas se restauran al abrir.
4. **Teclado completo.** Toda acción tiene atajo y aparece en la paleta de comandos.
5. **Sin sorpresas con secretos.** Siempre ocultos hasta que el usuario pide verlos.

## Layout principal

```
┌──────────────────────────────────────────────────────────────────────────────┐
│ Mi API                         [ Buscar / comandos  Ctrl+K ]    ● produccion ▾│
├───────────────────┬──────────────────────────────────────────────────────────┤
│ Mi equipo ▾       │  login ×   crear usuario ●   Pagos · listar ×      +     │
│ [+ Colección] [⌂] ├──────────────────────────────────────────────────────────┤
│ ▾ Mi API          │ [POST ▾] {{host}}/v1/users/:orgId              [ Enviar ] │
│   ▾ auth          ├────────────────────────────┬─────────────────────────────┤
│      POST login   │ Request                    │ Response                    │
│      POST refresh │ Params Headers(2) Body     │ 201 Created  182 ms  1.2 kB │
│   ▾ usuarios      │ Auth Tests Scripts …       │ Body Headers(8) Timeline …  │
│      GET  listar  │ ┌────────────────────────┐ │ ┌─────────────────────────┐ │
│      POST crear   │ │ {                      │ │ │ { "id": 981,            │ │
│ ▸ Pagos           │ │   "name": "{{name}}",  │ │ │   "name": "Ana Ruiz" }  │ │
│ ▸ Legacy  ⚠       │ │   "email": "{{mail}}"  │ │ │                         │ │
│                   │ │ }                      │ │ │                         │ │
│ Colecciones │ Hist│ └────────────────────────┘ │ └─────────────────────────┘ │
├───────────────────┴────────────────────────────┴─────────────────────────────┤
│ main ↑1  ·  2 sin guardar  ·  bóveda desbloqueada                            │
└──────────────────────────────────────────────────────────────────────────────┘
```

| Zona | Contenido |
|---|---|
| Barra superior | Nombre de la colección de la pestaña activa, búsqueda y paleta de comandos, selector de entorno de esa colección con su color |
| Barra lateral | Selector de workspace y, debajo, dos paneles: Collection (árbol con una raíz por colección) e History (historial de la colección activa). Por defecto son dos pestañas; se pueden poner uno encima del otro o sacar a su propia ventana. Se puede ocultar (`Ctrl+B`) y redimensionar |
| Pestañas | Una por request abierta, de cualquier colección; un punto indica cambios sin guardar. El nombre de la colección aparece en el tooltip, y delante del nombre ("Billing / Health") cuando dos pestañas de colecciones distintas se llaman igual |
| Barra de URL | Método, URL con resaltado de variables, botón de enviar o cancelar. Pegar un comando cURL convierte la request (ver abajo) |
| Panel de request | Pestañas de edición. Con la respuesta, en paneles que se mueven y redimensionan (ver abajo) |
| Panel de respuesta | Estado, tiempo, tamaño y pestañas de visualización |
| Barra de estado | La rama de git de la colección enfocada y cuántos de sus archivos cambiaron desde el último commit (`Branch: main · 3 changed`); un clic abre la ventana "Git". Solo aparece si la colección está en un repositorio |

**Paneles de la request y la respuesta** ([ADR 0015](adr/0015-disposiciones-con-egui-tiles.md)):
- Bajo la barra de URL, la request y su respuesta son dos paneles con pestaña ("Request", "Response"). Por defecto están lado a lado y con el mismo ancho, como en Bruno.
- Arrastrar la pestaña de un panel lo pone al lado del otro, debajo, encima o como otra pestaña del mismo sitio, y la línea entre ellos los redimensiona.
- `Ctrl+J` alterna entre lado a lado y uno encima del otro, conservando los tamaños. Si los dos paneles estaban como pestañas de un mismo sitio, vuelven a ponerse lado a lado.
- Las filas de pestañas de la request (Params, Headers…) y de la respuesta pasan a una segunda línea cuando el panel es estrecho, en lugar de ensanchar lo que hay debajo.
- **Sacar un panel a su propia ventana:** el botón con un recuadro y una flecha, a la derecha de la barra de pestañas de cada panel, lo abre en una ventana del sistema (un viewport de egui que se dibuja en el mismo frame que la principal).
  - El otro panel ocupa todo el sitio. El hueco del que salió se guarda, y el panel vuelve ahí al cerrar su ventana o con "Put back in the main window".
  - Los atajos funcionan también con el foco en esa ventana.
  - La ventana lleva la barra de título del sistema.
  - Se recuerda su tamaño, pero no su posición, porque en Wayland la elige el compositor.
  - Donde el sistema no deja abrir más ventanas, el panel sale en una ventana de egui dentro de la principal; así lo prueban las pruebas.
  - Solo hay ventanas sacadas mientras hay una request abierta. Cada una cuesta unos 2,4 MB ([docs/10](10-rendimiento-y-memoria.md#mediciones-de-f10)).
- **La barra lateral** tiene sus propios paneles, Collection e History, que funcionan igual:
  - Por defecto son dos pestañas de un mismo sitio, como siempre. Arrastrando una pestaña se pueden poner uno encima del otro, para ver el árbol y el historial a la vez.
  - Cualquiera de los dos se puede sacar a su propia ventana. Ahí sigue funcionando aunque la barra lateral esté oculta.
  - "Mostrar historial" trae al frente la pestaña History.
  - No se pueden arrastrar al área del editor, ni la request o la respuesta a la barra lateral: son dos árboles de paneles distintos ([ADR 0015](adr/0015-disposiciones-con-egui-tiles.md)).
- La disposición se recuerda, la del editor y la de la barra lateral, con los paneles que están en su propia ventana: al soltar un panel arrastrado o redimensionado se escribe en `layouts.yml`, en la carpeta de configuración, y al arrancar vuelve como quedó.
- La ventana **Layouts…** (menú de la aplicación o paleta) guarda la disposición de la pantalla con un nombre y lista las guardadas. Cada una se puede aplicar, renombrar (en la misma fila: Enter guarda, Esc cancela) o borrar.
  - Guardar con un nombre que ya existe reemplaza esa disposición.
  - "Restore default layout" vuelve a la de Bruno.
- Una disposición del archivo que no se entiende (de otra versión, o editada a mano) no se aplica: se avisa y se usa la predeterminada.

**Pegar un cURL en la barra de URL.** Si lo que se pega en el campo de la URL empieza por `curl `, no se pega como texto: la request pasa a ser la del comando (método, URL, params, headers, body y auth), y conserva su nombre, su posición, sus tests, sus ajustes, su documentación y sus ejemplos. Queda como un cambio sin guardar, que se puede deshacer descartándolo. Se intercepta el pegado antes de que lo vea el campo, que es de una línea y perdería los saltos de línea del comando. Una nota sobre las pestañas dice las opciones que no se conservaron (`-k`, `--proxy …`) o por qué el comando no se puede leer; desaparece al editar la URL. Escribir `curl` a mano no convierte nada.

**Copiar como cURL o como código.** En el menú de cada request del árbol (el submenú "Copy as": cURL, JavaScript con `fetch`, Python con `requests` y Go con `net/http`) y en la paleta, una acción por lenguaje para la pestaña activa. Copia al portapapeles la request **tal como se enviaría**: con el entorno activo, las variables de runtime, los secretos y el borrador de la pestaña, para pegarla en una terminal. Por eso lleva los secretos en claro; es una acción explícita del usuario. No envía nada: con OAuth 2.0 usa el token guardado si sigue valiendo (si no, sale sin él), y un `response(...)` que necesitaría enviar otra request queda vacío. Lo que no se pudo llenar queda vacío y el aviso lo dice ("Copied as cURL, with something missing: …"). El comando usa opciones largas, una por línea, con los valores entre comillas simples; las rutas relativas de los archivos pasan a absolutas, y Digest, NTLM y AWS SigV4 salen como `--digest`, `--ntlm` y `--aws-sigv4`.

El código de los otros lenguajes es un programa que se puede ejecutar tal cual: envía la request e imprime el estado y el cuerpo. Usa solo el cliente estándar de cada uno y lo que cada uno sabe hacer:

- **JavaScript (`fetch`)**: formularios con `URLSearchParams`, multipart con `FormData`, archivos leídos con `fs.openAsBlob` de Node (el aviso lo dice: en un navegador vienen de un input), `redirect: "manual"` si no se siguen redirecciones y `AbortSignal.timeout` si el timeout no es el de por defecto.
- **Python (`requests`)**: `data`, `files` y `allow_redirects`; siempre con `timeout`, porque `requests` espera para siempre sin él. Digest con `HTTPDigestAuth`; NTLM y AWS SigV4 con `requests_ntlm` y `requests-aws4auth`, y el aviso dice que hacen falta.
- **Go (`net/http`)**: solo los imports que usa, multipart con `mime/multipart`, `CheckRedirect` para no seguir redirecciones.

Una auth que el cliente del lenguaje no hace (Digest, NTLM o AWS SigV4 en `fetch` y en Go) no se pierde en silencio: el aviso dice que hay que añadirla con una biblioteca. Probado ejecutando el código de Python y de Go contra un servidor: envían lo mismo que apifast (JSON, multipart con archivo, formulario).

## Arranque y workspaces

La aplicación entra siempre directamente al visor, sin pantalla de bienvenida ([ADR 0009](adr/0009-workspaces-y-varias-colecciones.md)):

- Abre el último workspace usado, con sus colecciones desplegadas y sus pestañas como se dejaron.
- La primera vez crea "My workspace" en el directorio de datos (`default-workspace/`), que es también la carpeta donde "New collection…" propone crear las colecciones.
- Sin colecciones, el visor muestra un estado vacío con "New collection…" y "Open collection…".
- `apifast-gui <carpeta>`: si la carpeta tiene `workspace.yml`, abre ese workspace; si es una colección, la añade al workspace activo.

La cabecera de la barra lateral tiene:

- El **selector de workspace**, con New workspace…, Open workspace…, Rename y Forget (lo quita de la lista de esta máquina, sin borrar nada).
- **New collection…**: nombre y carpeta padre (por defecto, la del workspace); crea `<padre>/<nombre>` con su `opencollection.yml` y la añade al workspace.
- **Open collection…**: elige una carpeta. Si no tiene `opencollection.yml`, un aviso ofrece crear una ahí.

## Barra lateral

- Una raíz por cada colección del workspace, en su orden. Una raíz plegada no está cargada; desplegarla la carga. Una colección cuya carpeta ya no existe, o que no se puede leer, se marca con su error.
- Menú de la raíz: nueva request, nueva carpeta, entornos, clave de la colección, mostrar la carpeta, cerrar (la descarga y cierra sus pestañas, preguntando si hay cambios sin guardar) y quitar del workspace (no borra archivos).
- Árbol con carpetas plegables. Solo se dibujan las filas visibles.
- Arrastrar y soltar para reordenar (actualiza `seq`) y mover entre carpetas (mueve el archivo), dentro de la misma colección.
- El historial lateral es el de la colección de la pestaña activa, con su nombre encima. Cada entrada tiene un menú contextual:
  - **Rename…** le pone un nombre, que se edita en la misma fila: Enter lo guarda, Esc lo deja como estaba, y un nombre vacío se lo quita. La entrada se muestra por su nombre y el filtro también lo busca.
  - Una entrada con nombre se conserva aunque se llenen los límites del historial, y su respuesta también.
  - **Delete** la borra, con su respuesta guardada.
  - "Clear history…" vacía el historial de la colección, también las entradas con nombre, tras confirmarlo.
- Arriba del árbol, "New request" y "New folder" crean en la colección enfocada (la de la pestaña activa, o la última elegida en el árbol); desde el menú de una raíz, en esa colección.
- Una raíz en rojo no se pudo cargar (el motivo, al pasar el ratón); en ámbar, la colección comparte secretos y falta su clave en esta máquina.
- Soltar un elemento sobre la raíz de su colección lo lleva al nivel superior; no se puede soltar en otra colección.
- Menú contextual: nueva request, nueva carpeta, duplicar, renombrar, borrar, ejecutar carpeta, mostrar en el explorador de archivos, copiar como cURL.
- Filtro rápido por nombre, método o tag (`Ctrl+F`).
- Los archivos con error de parseo aparecen marcados y se pueden abrir como texto.

## Panel de request

| Pestaña | Contenido |
|---|---|
| Params | Tabla de parámetros de query y de ruta, sincronizada con la URL |
| Headers | Tabla clave/valor; los heredados aparecen atenuados con su origen |
| Body | Selector de tipo y editor: código, tabla de formulario, partes multipart o archivo (ver abajo) |
| Auth | Selector de tipo y sus campos; "heredada" muestra de quién. Con OAuth 2.0 (propia o heredada), el estado del token guardado ("valid for 52 min", "expired", ninguno) y los botones "Get new token" y "Forget token" |
| Vars | Variables propias de la request (`Vars (2)`: cuántas están activas): activa, nombre, valor con `{{…}}` y tipo, y una fila vacía para añadir otra. Tapan las de la colección, el entorno y las carpetas. Se guardan en `runtime.variables` del archivo con la request. Las de una carpeta o de la colección, en la ventana "Variables…" del menú del árbol |
| Tests | Aserciones (expresión, operador, valor esperado) y capturas (expresión, variable, ámbito) |
| Scripts | Un editor de JavaScript por tipo: Before request, After response y Test script (`Scripts (2)`: cuántos tipos tienen código). Los de una carpeta o de la colección, en la ventana "Scripts…" del menú del árbol |
| Docs | Markdown con vista previa |
| Ajustes | Timeout, redirecciones, TLS; cada uno con "heredar" |
| Examples | Ejemplos guardados (`Examples (2)`): cada uno plegado con su estado, nombre editable y botón para borrarlo; al abrirlo, la descripción editable, la request enviada, los headers y el body de la respuesta, de solo lectura |

### Requests WebSocket

- En la barra de URL, `WS` ocupa el lugar del selector de método, y en el árbol la request lleva `WS` en vez de su método.
- La pestaña Body se llama `Messages (2)`: un selector del mensaje que se muestra, "Add message" (con el tipo del mensaje mostrado) y "Remove"; del mensaje mostrado, su tipo (JSON, XML o Text, con "Format" para los dos primeros y su atajo), su nombre (opcional si es el único) y su texto con las variables resaltadas. Mostrar un mensaje no lo marca como `selected`: ver no ensucia la request.
- No tiene las pestañas Tests ni Examples: una conexión no tiene una respuesta que comprobar o guardar. Su pestaña Scripts solo tiene el previo, que corre antes del handshake.
- **Conectar:** el botón de la barra de URL dice "Connect" y, con la conexión abierta, "Disconnect", que la cierra normalmente (código 1000). Junto al mensaje mostrado, "Send" lo envía tal como está en pantalla (con su borrador), renderizado con las variables; sin conexión está deshabilitado y lo explica al pasar el cursor.
- En el historial, la conexión lleva `WS`, como en el árbol.

### Requests gRPC

- En la barra de URL, `gRPC` ocupa el lugar del selector de método, y en el árbol la request lleva `gRPC`.
- La pestaña Body se llama `Messages (1)`: el método (`/paquete.Servicio/Metodo`), cómo transmite (unario, streaming del cliente, del servidor o bidireccional, o "Not known yet"), el archivo `.proto` (vacío: se pregunta al servidor por reflection) y los mensajes, como los de WebSocket pero siempre en JSON, con "Format" y su atajo.
- "Load methods" lee el `.proto` o, sin uno, le pregunta al servidor (reflection), en segundo plano; "Pick a method" lista los métodos encontrados, y elegir uno pone su ruta y cómo transmite. Un error al cargarlos se muestra al lado. Los métodos se guardan mientras la colección está abierta, por URL, `.proto` y entorno.
- **Mensajes con esquema:** con los métodos cargados y el método elegido entre ellos, el editor de mensajes completa según su tipo de entrada, como el de GraphQL (flechas, Enter o Tab, Esc y `Ctrl+Espacio`): los campos del objeto abierto que faltan (con su nombre en JSON, `userId`, y su tipo al lado), también los de los mensajes anidados, en listas y en los valores de un mapa; los valores de un enum; y `true` o `false`. Fuera de una cadena pone la clave con sus comillas y `: `; dentro, solo el nombre. Donde no puede saberlo (dentro de un `{{template}}`, en las claves de un mapa) no sugiere nada.
- **Llamar:** el botón de la barra de URL dice "Call", y llamar envía el mensaje mostrado; durante la llamada dice "Cancel", que la cancela. Si el cliente del método transmite (o no se sabe), junto al mensaje aparecen "Send", que envía el mensaje mostrado tal como está en pantalla, y "End stream", que termina el stream del cliente para que el servidor responda y cierre; sin llamada están deshabilitados y lo explican al pasar el cursor.
- El panel de respuesta muestra "In call" y la pestaña Messages en vivo, como una conexión WebSocket; al terminar, la última entrada es el estado (`closed by the server  0 OK`). Una conexión o una llamada nueva, también desde el historial, abre en Messages. En el historial la llamada lleva `gRPC`.
- La pestaña Headers se llama Metadata. No tiene las pestañas Params, Tests, Scripts ni Examples.

### Bodies multipart y de archivo

- **Multipart:** una fila por parte con casilla, nombre, tipo ("Text" o "Files"), `Content-Type` (vacío: lo elige apifast) y botón para quitarla. Una parte de texto tiene su valor con las variables resaltadas; una de archivos, su lista (nombre, y la ruta al pasar el cursor) con "Choose files…", que abre el diálogo del sistema y admite varios. "Add part" añade una parte. Cambiar de formulario a multipart conserva los campos como partes de texto, y al revés se conservan las partes de texto.
- **Archivo:** la ruta (editable a mano o con "Choose…") y su `Content-Type`.
- Un archivo dentro de la colección se guarda con su ruta relativa y con `/`, así la colección sigue funcionando en otra máquina; uno de fuera, con la ruta absoluta. Como Bruno.
- El diálogo se abre en otro hilo: la interfaz no se bloquea mientras está abierto.
- Un body de archivo de Bruno con varias variantes muestra la seleccionada; al guardar, solo cambia esa y las demás se conservan.

### Tablas clave/valor

Params, headers, path params y los campos de un formulario usan la misma tabla, al estilo de Bruno:
- Un solo marco con líneas finas entre filas y columnas, y una fila de encabezado (Name, Value) en texto tenue.
- Los campos no tienen borde propio. La celda con el foco se marca con el acento, y la fila bajo el ratón se resalta.
- Nombre y valor van en monoespaciada; las variables se resaltan en el valor.
- Casilla para habilitar o deshabilitar cada fila. Una fila deshabilitada se ve atenuada.
- La papelera para quitar la fila solo se ve al pasar por ella, aunque el botón está siempre ahí para el teclado y los lectores de pantalla.
- Siempre hay una fila vacía al final para añadir.
- Modo de edición masiva: la tabla como texto, una línea por entrada con el formato `nombre: valor`; las que empiezan por `//` se conservan sin enviarse.
- Autocompletado de nombres de header y de variables.

### Pestaña Tests

- Dos tablas con la misma mecánica que las de clave/valor (casilla, fila vacía al final, botón para quitar): **aserciones** y **capturas**. La pestaña cuenta las que están habilitadas: `Tests (3)`.
- La expresión sugiere `res.status`, `res.headers.`, `res.body.`, `res.responseTime` y `res.size` mientras se escribe.
- El operador es un menú con los 28 de Bruno. Al elegir uno que no lleva valor (`isNull`, `isEmpty`…), el campo del valor esperado se sustituye por "no value" y el valor se descarta; al volver a uno que lo lleva, empieza vacío.
- El valor esperado es un campo de plantilla: resalta las variables como el resto.
- El ámbito de una captura es `runtime`, `request`, `environment` o `collection`. Lo capturado para el entorno activo o para la colección se usa al momento, y un aviso sobre el editor ofrece guardarlo en su archivo o descartarlo; ese aviso también recoge lo que los scripts piden conservar con `{persist: true}`.

### Editor de código

- Resaltado para JSON, XML, SPARQL, GraphQL y texto con plantillas.
- El body GraphQL tiene dos editores: la operación ("Query", con palabras clave, `$variables`, argumentos, strings y comentarios resaltados) y sus variables en JSON. Elegir GraphQL sobre un JSON que ya es `{"query": …, "variables": …}` (como los que dejaban otros importadores) lo separa; volver a texto conserva la operación.
- Debajo, la sección **Schema**: "Fetch schema" (o "Fetch again") le pide el esquema al servidor en segundo plano, con un indicador mientras tanto, y dice cuántos tipos tiene o por qué falló. Si falla, el esquema anterior se sigue mostrando.
- El **explorador** muestra los tipos raíz (`Query`, `Mutation`, `Subscription`) y todos los tipos con su clase, filtrables por nombre. En un tipo: sus interfaces, su descripción y sus campos con argumentos (y sus valores por defecto) y el tipo que devuelven (`[User!]!`), los valores de un enum, los campos de un input y los tipos de una unión. Cada nombre de tipo es un enlace; "Back" vuelve y la ruta recorrida se muestra arriba. Lo obsoleto aparece tachado y marcado.
- Con un esquema, el editor de la operación **autocompleta**: los campos del tipo cuya selección está abierta (siguiendo campos, alias, `... on Tipo` y fragmentos), los argumentos del campo cuyos paréntesis están abiertos (sin los ya dados), y como valor las `$variables` que declara la operación, los valores de un enum o `true`/`false`; los tipos después de `on` y en las declaraciones de variables, y `query`, `mutation`, `subscription` o `fragment` al empezar una definición. Lo obsoleto no se sugiere. Dentro de un string, un comentario o una `{{variable}}` no sugiere nada.
- La lista se abre al escribir un nombre (o después de `{`, `(`, `:` o `$`) y con `Ctrl+Espacio` donde no se abriría sola. Mientras está abierta, las flechas se mueven en ella y no en el texto, Enter o Tab ponen la sugerencia en lugar de la palabra, y Esc la cierra sin quitar el foco al editor; un clic también elige.
- Formatear (`Alt+Shift+F` o el botón Format) JSON y XML, con dos espacios de sangría. El formateador solo mueve espacios, así que acepta `{{variables}}` donde va un valor (`"id": {{id}}`). Si los corchetes o las etiquetas no cuadran, o algo queda sin cerrar, no cambia nada y dice en qué línea está el problema.
- Buscar y reemplazar (pendiente).
- Las variables se resaltan: las que se resuelven, sobre un tinte de su color; las que no existen, en otro color y subrayadas, para que el color no sea la única señal; las que se generan al enviar (`{{$...}}`, `{{?...}}`, `process.env`, funciones), en un tercer color.
- Al pasar el cursor sobre una variable: valor, ámbito de origen y enlace para editarla.

La edición con resaltado se limita a unos 200 KB: con más texto, egui tarda demasiado en cada tecla ([spike 2](spikes/02-interfaz-egui-vs-iced.md)). Por encima de ese tamaño, el body se edita como texto plano o se abre en el visor de solo lectura.

## Panel de respuesta

| Pestaña | Contenido |
|---|---|
| Body | Vista formateada, cruda o previsualización (imagen, HTML). Filtro JSONPath o XPath |
| Headers | Tabla de headers recibidos |
| Cookies | Cookies que fija la respuesta (`Cookies (2)`), leídas como las lee el tarro: nombre, valor, dominio, ruta, caducidad y atributos. Las respuestas abiertas desde el historial no tienen: los `Set-Cookie` se guardan ocultos |
| Timeline | Eventos del envío con sus tiempos |
| Sent | La request tal como salió: método y URL final, headers y body ya resueltos, con "Copy" (como texto HTTP). Los secretos se enmascaran; los valores de `Authorization`, `Proxy-Authorization` y `Cookie` nunca se guardan. Lo que añade el transporte (cookies del tarro, firmas, `Content-Length`) no aparece. Del body de texto se guardan 64 KB. Una respuesta anterior a esta versión lo dice en vez de mostrarlo |
| Tests | Tests de los scripts, sus errores y su consola; aserciones (primero las que fallan, con su motivo) y capturas con su valor; la pestaña dice `Tests 2/3` (aserciones y tests de scripts) en verde o en rojo |
| Events | Solo para un `text/event-stream`: sus eventos (`Events (12)`), en vivo mientras llegan |
| Messages | Solo para una conexión WebSocket o una llamada gRPC: lo enviado y lo recibido, los errores y el cierre (`Messages (4)`), en vivo mientras está abierta. Una conexión no tiene la pestaña Tests |

- Los cuerpos grandes se muestran por ventanas; el formateo se desactiva por encima de un umbral (2 MB) y se ofrece verlos en crudo o guardarlos. La vista "Pretty" formatea y colorea JSON y XML; si no se pueden formatear (HTML con `<br>`, JSON roto), se muestran tal cual, coloreados y con un aviso. Los bodies binarios no se dibujan: se indica su tamaño.
- El Timeline lista, con su tiempo desde el inicio, cada request que sale y, debajo, su conexión: `DNS api.test → 10.0.0.1 (1.5 ms)`, `Connected to 10.0.0.1:443 (0.8 ms)` y `TLS handshake, TLSv1.3 (4.1 ms)`, o `Reused connection to 10.0.0.1:443`; luego cada redirección seguida, la llegada de los headers, el final del body y, si llegó comprimido, `Decompressed gzip: 3.1 KB`. Sobre las pestañas, el tamaño de un cuerpo comprimido dice los dos: `12.0 KB (3.1 KB gzip)`.
- **Filtro del body:** sobre un body JSON o XML que se muestra formateado (hasta el umbral de 2 MB), un campo filtra con JSONPath (`$.items[*].id`, `$..name`, `$.items[?@.active]`) o XPath (`//item/@id`, `count(//item)`). En JSON muestra el valor seleccionado, o un array con varios, formateado y coloreado; en XML, el texto de cada nodo, uno por línea. Encima dice cuántos seleccionó, y una expresión inválida muestra dónde falla. Con el campo vacío se ve el body entero. El filtro se mantiene al cambiar de respuesta, para comparar el mismo campo entre envíos.
- **Server-Sent Events:** mientras llega un stream el panel muestra su estado, los bytes recibidos y la pestaña Events, que sigue el final de la lista; el botón de enviar dice "Stop", que termina el stream y conserva lo recibido como la respuesta (con su historial, aserciones y capturas). Cada evento ocupa una línea (número, nombre, id y el comienzo de sus datos); un filtro busca en nombre, id y datos, y el evento seleccionado muestra sus datos completos, formateados si son JSON, y su `retry`. La lista en vivo guarda los últimos 10 000 eventos; terminado el stream (o abierto desde el historial) se lee del body guardado, hasta 16 MB, y si es más largo un aviso remite a la pestaña Body.
- **WebSocket:** mientras la conexión está abierta el panel muestra el `101`, "Connected", los bytes del log y la pestaña Messages, que sigue el final de la lista. Cada entrada ocupa una línea: número, cuándo desde que se abrió (`+12 ms`), qué fue (sent, received, error, closed o closed by the server, cada uno con su color) y el comienzo del mensaje (uno binario, su tamaño y sus bytes en hexadecimal) o el código y motivo del cierre. Un filtro busca en el texto y en qué fue; la entrada seleccionada muestra el mensaje completo, formateado si es JSON. Cerrada la conexión (o abierta desde el historial), la lista se lee del log guardado, como los eventos.
- **History (n)**, a la derecha del estado, lista las respuestas anteriores de la request, las más nuevas arriba, con su estado, nombre, hace cuánto y cuánto tardaron, como el historial lateral. Elegir una la abre en la pestaña; el menú contextual de cada una la renombra o la borra. Un clic fuera de la lista o Esc la cierra. No aparece si la request no tiene entradas.
- La pestaña Tests enmascara el valor de una captura secreta. Una respuesta abierta desde el historial no tiene resultados: no se guardan en él.
- **Capturas para el entorno:** las de ámbito `environment` se usan enseguida como variables de runtime, y un aviso sobre el editor dice cuáles se capturaron para el entorno activo, con "Save to environment" y "Discard". Al guardar, cada valor se escribe en el archivo del entorno, conservando su tipo; si la variable es secreta, va a la bóveda (local), nunca al archivo. Las capturas de envíos seguidos se acumulan en el mismo aviso. Sin entorno activo no hay aviso.
- Acciones: copiar, guardar a archivo, guardar como ejemplo, "guardar como variable" desde un valor seleccionado.
- **Guardar como ejemplo** ("Save as example", junto a "Copy"): añade la respuesta a los ejemplos de la request como un cambio más, con un nombre según su estado (`200 OK`, `200 OK (2)`…). La request queda con cambios sin guardar y el ejemplo llega al archivo con `Ctrl+S`, como cualquier edición; así nunca pisa un borrador. Se guarda la request tal como está escrita y la respuesta sin sus `Set-Cookie` (son sesiones, y el archivo va a git). Un body binario o de más de 1 MB no se guarda, y el aviso dice por qué.
- Selector de respuestas anteriores de la misma request.

## Entornos y variables

- El selector de entorno está siempre visible y muestra el color del entorno. Un entorno marcado como "de cuidado" (por ejemplo producción) tiñe la barra superior (pendiente: OpenCollection no tiene esa marca; se decidirá dónde guardarla).
- Los cambios del editor de entornos se acumulan en una copia y se escriben con Save. Así una tabla a medio editar no cambia lo que usa un envío en curso.
- Editor de entornos (`Ctrl+E`): lista de entornos a la izquierda y tabla de variables a la derecha.
- Columnas de la tabla: habilitada, nombre, valor, tipo y clase de secreto (normal, solo local, compartido).
- Marcar una variable como secreta la hace **solo local**. Compartirla con el equipo es una acción aparte (la casilla Shared, con una explicación breve de lo que implica).
- El valor de un secreto se escribe en un campo oculto. Su estado (guardado en esta máquina, compartido, bloqueado porque falta la clave de la colección, o sin valor) se ve en el campo vacío, al pasar el ratón y en su nombre accesible. Reveal lo muestra 15 segundos.
- Los valores guardados que ya no usa ninguna variable secreta se listan bajo la tabla, con un botón para olvidarlos.
- **Editar una variable desde donde se usa**, como en Bruno: `Ctrl+clic` sobre una `{{variable}}` de cualquier campo (URL, tablas, editores de body y de auth), o `F2` con el cursor de texto dentro, abre una ventana pequeña. Muestra lo que vale ahora y de dónde viene, un campo con el valor y "Guardar en": la request, cada una de sus carpetas, el entorno activo o la colección. Viene elegido el ámbito donde está escrito el valor que ve la request; si un script o una captura lo tapan, el del archivo que tapan; si no existe, la request.
  - En la request va a su borrador, que se guarda con `Ctrl+S`; en una carpeta o la colección se escribe en su archivo, y en el entorno, en el suyo.
  - Un secreto no se escribe ahí: el de un entorno se cambia en la ventana de entornos, y los demás ámbitos no guardan valores secretos.
  - "Global" no aparece mientras no exista el ámbito `Global`.
- El tooltip de una variable recuerda cómo editarla.
- Entornos globales del workspace: cuando el workspace tiene alguno, la barra superior muestra un segundo selector, "Global environment", junto al del entorno de la colección. Se editan en su propia ventana, "Global environments…", desde la ventana de entornos, con la misma tabla. Un secreto global guarda su valor solo en esta máquina, así que su fila no tiene la casilla "Shared". El editor de `{{variable}}` ofrece también el entorno global activo.
- Vista "todas las variables": cada variable efectiva con su valor y el ámbito del que procede.
- Esa vista y el tooltip de una `{{variable}}` muestran lo que usará el próximo envío. Eso incluye lo que fijaron los scripts (`bru.setVar`, `bru.setCollectionVar`, `bru.setEnvVar`…) y las capturas, que tapan los valores de los archivos mientras la colección está cargada. El origen dice "Fijada por un script" o "Capturada de una respuesta", y la columna de lo tapado nombra el ámbito del archivo. Tras cada envío se recalculan todas las pestañas de la colección, no solo la enviada.

## Menú de la aplicación y "Acerca de"

A la derecha de la barra superior hay un botón de menú, al estilo de GNOME. Sus tres líneas se dibujan, no son un carácter de la fuente. Abre Ajustes, Atajos de teclado, Importar…, Acerca de apifast y Salir. Son las mismas acciones de la paleta: el menú se cierra al elegir una, también desde el teclado o un lector de pantalla. En macOS se usa el mismo botón; la barra de menú nativa queda pendiente hasta poder probarla allí.

"Acerca de apifast" muestra:

- El icono, el nombre y qué es apifast, con enlaces al sitio y a la página para reportar errores.
- La versión con su commit y la licencia (MIT o Apache-2.0).
- El sistema (`PRETTY_NAME` de `/etc/os-release`, la arquitectura, el escritorio y el tipo de sesión) y los gráficos (backend de wgpu, adaptador y driver).
- Las carpetas de datos y de ajustes.
- Las dependencias, plegadas: cuántas hay, las cinco licencias más usadas con su cuenta y una lista con el nombre, la versión y la licencia de cada una. La genera el script de compilación con `cargo metadata --offline --locked --filter-platform <target>`: solo lo que se ejecuta en esa plataforma, sin dependencias de compilación ni de pruebas, y sin los crates de apifast. Si `cargo metadata` falla, compila igual y la ventana dice que la lista no estaba disponible.
- "Copiar para un reporte de error", que copia la versión, el sistema y los gráficos.

## Ajustes de la aplicación

`Ctrl+,` (o "Settings" en la paleta) abre los ajustes: una lista de secciones a la izquierda y la elegida a la derecha. Cada cambio se aplica en el momento y se guarda en `settings.yml` de la carpeta de configuración, que se puede editar a mano. Una entrada que no se entiende se ignora y se avisa. "Restore defaults" restablece todo.

| Sección | Ajustes |
|---|---|
| General | Idioma (`language`). Abrir el último espacio de trabajo al iniciar (`reopen_workspace`; si no, el de por defecto). Preguntar antes de cerrar con cambios sin guardar (`confirm_close`, apagado por defecto: los borradores se guardan igual y vuelven al abrir). |
| Apariencia | Tema (`theme`). Estilo (`style`: `original`, `amber`, `ember`; ver [Estilos](#estilos)). En Linux, barra de título de apifast o del sistema (`own_title_bar`). Color de acento (`accent`: `style`, el del estilo, o `blue`, `green`, `teal`, `purple`, `pink`, `orange`; cada uno con un tono claro y otro oscuro que cumplen AA en cada estilo). Elegir un estilo vuelve el acento a `style`. Escala (`ui_scale`). Densidad (`density`: `compact`, `normal`, `comfortable`), que cambia el espacio entre controles y dentro de los botones. |
| Editor | Fuente del código (`code_font`: un archivo TTF u OTF, que va antes que la incluida; vacío, la incluida). Tamaño del código (`code_size`, de 9 a 24 pt). Lo que inserta Tab (`tab_size`: 0 para un tabulador, o 2, 4 u 8 espacios; Shift+Tab sigue quitando sangría). Ajustar las líneas largas (`wrap_lines`; si no, desplazamiento horizontal). Números de línea (`line_numbers`, activados por defecto). Y el tamaño máximo de una respuesta que se muestra formateada (`pretty_limit_mb`). |
| Red | Tiempo de espera por defecto (`timeout_s`; 0 es sin límite), para las requests cuya colección, carpetas y request no ponen uno: el panel de ajustes de la request lo muestra como el valor por defecto. Proxy, TLS y cookies, descritos abajo. |
| Atajos | Un botón que abre el editor de atajos. |
| Datos | Historial y respuestas guardadas, el registro, y las carpetas en uso (datos, configuración y registro), cada una con un botón que la abre en el gestor de archivos. Debajo, el espacio que ocupa la carpeta de datos, medido en segundo plano. |

Con "Preguntar antes de cerrar", cerrar la ventana con pestañas sin guardar abre una pregunta: "Save all and close" guarda todas y cierra cuando terminan (si un guardado falla, se pregunta de nuevo), "Close without saving" cierra (los cambios quedan como borradores) y "Cancel" se queda.

## Ajustes de la colección

"Collection settings…" en el menú de la raíz de una colección cargada abre sus ajustes: el proxy (el de la aplicación, ninguno o el suyo: protocolo, host, puerto, credenciales y hosts directos) y los certificados de cliente (una fila por certificado: activo, host, certificado y clave PEM; "Add certificate" añade uno). Se guarda en `opencollection.yml` al pulsar "Save", y los envíos siguientes ya van por él. Un aviso recuerda que la contraseña queda en el archivo, como en Bruno. Debajo, las sobrescrituras de DNS: una fila por entrada (activa, host e IP, con "not an IP address" en rojo si no lo es) y "Add override"; se guardan en `.apifast/collection.yml`.

En los ajustes de la aplicación, la sección TLS tiene un archivo de CA adicional (con "Choose…") y "Do not check certificates", que muestra un aviso en rojo mientras está activa. La sección Proxy elige el del sistema, ninguno o uno manual, para las colecciones que heredan el suyo. Su contraseña se guarda aparte con "Save password", sellada; el campo muestra "saved, sealed" cuando hay una.

## Cookies

"Variables…" en el menú de la raíz de una colección cargada o de una carpeta abre sus variables, con la misma tabla que la pestaña Vars. Las ven todas las requests de dentro. Se guardan en `request.variables` de `opencollection.yml` o de `folder.yml` al pulsar "Save", conservando el resto del archivo, y las pestañas abiertas las ven en el momento. Un secreto conserva su nombre y su marca, pero no se le puede escribir valor: solo los entornos guardan valores secretos, en la bóveda.

"Cookies…" en el menú de la raíz de una colección cargada, o la acción "Cookies" de la paleta, abre el tarro de la colección enfocada:

- Las cookies por dominio, con nombre, valor (cortado; entero al pasar el cursor), ruta, caducidad en UTC ("Session" si no tiene, "Expired" en rojo si ya caducó) y atributos (`subdomains`, `Secure`, `HttpOnly`, `SameSite`).
- "Edit" y "Delete" en cada cookie, "Delete domain" en cada dominio, "Add cookie" y "Delete all" (con confirmación).
- El formulario edita nombre, valor, dominio, ruta, caducidad (`2030-01-31 12:00:00`, vacía para una de sesión), `SameSite` y las casillas "Only this host", "Secure" y "HttpOnly". Dice qué campo está mal y no guarda hasta que todo es válido. Cambiar el nombre, el dominio o la ruta sustituye a la cookie editada.
- Cada cambio se guarda enseguida, sellado.

Los ajustes de la aplicación tienen una sección Cookies con "Send cookies" y "Store cookies".

## Git

La ventana "Git" (barra de estado, o "Git…" en la paleta) es el repositorio de la colección enfocada ([ADR 0014](adr/0014-git-con-gitoxide.md)):

- Arriba, la rama y un selector con las demás, con "Switch" para cambiar, y "Refresh" para leer el repositorio de nuevo. Lo último que pasó (`Committed 2 file(s): 1a2b3c4`, `Switched to feature`) o por qué falló queda debajo.
- La lista de archivos que cambiaron desde el último commit (`A`, `M`, `D`), cada uno con su casilla, marcada por defecto. Al elegir uno, al lado sale qué cambió en él campo a campo: cada campo con sus líneas de antes (`-`) y de después (`+`). Un archivo nuevo o borrado lo dice sin detallar.
- El mensaje y "Commit (n)", para los archivos marcados.

El estado se refresca solo al abrir la colección, cuando cambian sus archivos (también al guardar desde apifast) y tras un commit o un cambio de rama; un commit hecho con `git` desde fuera se ve al pulsar "Refresh" o al volver a abrir la ventana. Cambiar de rama se rechaza mientras una pestaña de la colección tenga cambios sin guardar, o un archivo seguido del repositorio tenga cambios; después, el árbol y las pestañas siguen a los archivos como con cualquier cambio externo.

## Runner

"Run…" en el menú de la raíz de una colección o de una carpeta abre la ventana del runner sobre ella.

- **Formulario:** subcarpetas, tags que incluir y que excluir (separados por comas), pausa entre requests, iteraciones, archivo de datos (CSV o JSON, con el selector del sistema; con datos, las iteraciones se desactivan) y detener al primer fallo. "Run" lo lanza con el entorno activo de la colección y sus variables de runtime.
- **Durante la ejecución:** barra de progreso (`3 / 10`), la request que se está enviando con su iteración, y "Stop". La ejecución sigue en segundo plano si se cierra la ventana; solo hay una a la vez.
- **Resultados:** una fila por request terminada: PASS, FAIL o ERROR, nombre (con la iteración si hay varias), ruta, estado y duración; debajo, las aserciones que fallan o el error. El nombre es un enlace que abre la request con esa respuesta y sus resultados en la pestaña Tests. Al terminar: los totales, las omitidas con su motivo y "Save report:" en HTML, JUnit o JSON, que pide dónde guardarlo.
- Cada request del runner queda en el historial, y lo capturado sigue disponible para los envíos siguientes. Las capturas de ámbito `environment` del runner no se ofrecen para guardar en el entorno.

## Importar

"Import…", junto a "New collection…" y "Open collection…" en la barra lateral, o la acción "Import…" de la paleta, abre la ventana de importación:

1. Se elige el archivo, con el diálogo del sistema o escribiendo la ruta: una exportación de Postman (colección v2.0 o v2.1), con sus entornos si se quiere, una de Insomnia (v4 o v5), una especificación OpenAPI 3 en JSON o YAML, o una colección de Bruno en `.bru` (su carpeta, con "Folder…"). El formato se reconoce solo.
2. "Review" lee los archivos y muestra el plan: la colección con cuántas carpetas, requests y entornos crea, la ruta de cada una, y lo que no se conservó ("Not kept"), con dónde estaba. Un archivo que no es de Postman dice por qué.
3. La carpeta de la colección nueva se propone a partir de su nombre, dentro del workspace activo; las dos se pueden cambiar.
4. "Import" escribe exactamente el plan revisado y abre la colección en el workspace. Si los archivos cambiaron desde la revisión, hay que revisarlos otra vez. Nunca escribe sobre una carpeta que ya tiene colección: el plan sigue ahí para elegir otra.

La lectura y el plan los hace el núcleo, fuera del hilo de la interfaz; la colección leída se guarda hasta que se importa o se cierra la ventana.

### Importar otra vez

"Import again…", en el menú de una colección importada del árbol, trae una versión nueva de su fuente sin pisar lo editado ([ADR 0010](adr/0010-reimportacion.md)):

1. Propone el archivo de la última importación (o la carpeta, para Bruno); se puede elegir otro.
2. "Review" muestra cuántas requests son nuevas, cambiaron o siguen igual, y una casilla por cada una que no sigue igual: nueva, cambiada en la fuente, cambiada en la fuente y aquí, borrada aquí, o ya no está en la fuente. Vienen marcadas las nuevas y las cambiadas solo en la fuente.
3. "Apply" aplica lo marcado y recarga la colección. Lo no marcado se vuelve a ofrecer la próxima vez.

En una colección que no salió de una importación, la ventana lo dice y no ofrece nada.

### Exportar a Postman

"Export to Postman…", en el menú de una colección del árbol, pide dónde guardar (propone `<colección>.postman_collection.json`) y escribe la colección y, junto a ella, todos sus entornos como `<nombre>.postman_environment.json`. Un aviso dice dónde quedó y lo que no se conservó (los primeros, con la cuenta del resto), o por qué no se pudo escribir. Lo que se traduce es lo de [`apifast export`](08-tests-y-runner.md#apifast-export).

## Bóveda

- La clave de la colección no se pide nunca a quien la creó (se genera con el primer secreto compartido) ni a una máquina que ya la tiene: queda guardada, envuelta con la clave maestra.
- Al abrir una request de una colección con secretos compartidos y sin clave en esta máquina, un aviso no bloqueante sobre la request ofrece pegar la clave; su raíz en el árbol lleva una marca.
- La ventana "Collection key" (menú de la raíz o paleta, para la colección activa) muestra la clave para pasarla al equipo cuando no se recuerda, con botón de copiar, y la rota tras una confirmación que explica que el equipo necesitará la nueva y que los valores antiguos siguen en el historial de git.
- Diálogo "Compartir clave": muestra la clave legible, con botón de copiar y advertencia sobre cómo compartirla.
- Los campos secretos tienen un botón de revelar que se vuelve a ocultar solo.
- Indicador del estado de la bóveda en la barra superior (todavía no hay barra de estado): aparece cuando la clave maestra está en el archivo de respaldo en lugar del keyring, con la explicación al pasar el ratón.

## Paleta de comandos

`Ctrl+K` abre un buscador único para:

- saltar a cualquier request por nombre o URL,
- ejecutar acciones (nueva request, cambiar entorno, importar, abrir ajustes),
- cambiar de colección.

Búsqueda difusa, resultados recientes primero y el atajo de cada acción a la derecha.

## Atajos por defecto

| Acción | Atajo |
|---|---|
| Enviar request | `Ctrl+Enter` |
| Cancelar envío | `Esc` |
| Guardar / guardar todo | `Ctrl+S` / `Ctrl+Shift+S` |
| Paleta de comandos | `Ctrl+K` |
| Cambio rápido de request | `Ctrl+P` |
| Nueva request | `Ctrl+N` |
| Cerrar pestaña / reabrir | `Ctrl+W` / `Ctrl+Shift+T` |
| Pestaña siguiente / anterior | `Ctrl+Tab` / `Ctrl+Shift+Tab` |
| Ir a la pestaña N | `Ctrl+1` … `Ctrl+9` |
| Foco en la URL | `Ctrl+L` |
| Editor de entornos | `Ctrl+E` |
| Filtrar barra lateral | `Ctrl+F` |
| Mostrar u ocultar barra lateral | `Ctrl+B` |
| Cambiar disposición de paneles | `Ctrl+J` |
| Duplicar / renombrar | `Ctrl+D` / `F2` |
| Formatear body | `Alt+Shift+F` |
| Editar la variable bajo el cursor | `F2` con el cursor de texto dentro de una `{{variable}}`, o `Ctrl+clic` sobre ella. Renombrar con `F2` es sobre una fila del árbol, así que no chocan |
| Zoom | `Ctrl+=` / `Ctrl+-` / `Ctrl+0` |
| Mostrar historial | (sin atajo) |
| Editor de atajos | (sin atajo; desde la paleta o el menú) |
| Salir | `Ctrl+Q` (pregunta antes si hay cambios sin guardar y los ajustes lo piden) |
| Acerca de apifast | (sin atajo; desde la paleta o el menú) |

En macOS, `Ctrl` se sustituye por `Cmd`. Todos los atajos se pueden reasignar desde el editor de atajos; se guardan en `keymap.yml`, solo los que cambian:

```yaml
send: Ctrl+R
palette: [Ctrl+K, Ctrl+Shift+P]
reopen_tab: []        # sin atajo
```

Mientras la paleta está abierta o el editor espera una combinación, los demás atajos no actúan. `Esc` solo cancela un envío cuando hay uno en curso; si no, queda libre para cerrar diálogos.

## Estados y mensajes

| Situación | Comportamiento |
|---|---|
| Envío en curso | El botón pasa a "Cancelar"; el timeline se llena en vivo |
| Error de red | Mensaje claro en el panel de respuesta, con el detalle en el timeline |
| Variable sin resolver | Aviso antes de enviar, con la lista |
| Archivo cambiado desde fuera | Si no hay cambios locales, se recarga; si los hay, se ofrece comparar |
| Archivo borrado desde fuera | La pestaña queda como "sin archivo" y se puede volver a guardar |
| Colección vacía | Pantalla inicial con "nueva request", "importar" y "abrir carpeta" |

## Temas y accesibilidad

- Tema claro y oscuro, siguiendo el del sistema por defecto; se puede fijar uno desde la paleta. El estilo, el color de acento y la densidad se eligen en los ajustes. `theme::apply_style` guarda el estilo en el contexto de egui (`theme::style`), y `theme::palette` reconoce el acento por el color de enlace de los visuals.
- Las ventanas usan el color de fondo y los campos el de superficie, con borde, para que un campo se distinga siempre de lo que lo rodea.
- Las tablas con campos editables se componen fila a fila con anchos repartidos, no con `egui::Grid`: en una celda de grid un campo solo recibe el ancho que su columna midió el frame anterior y no crece.
- Los campos de una línea centran su texto en vertical (`Align2::LEFT_CENTER`): con controles altos, egui lo escribiría arriba. El checkbox de cada fila se limita al tamaño de su cuadro, porque egui lo hace al menos tan ancho como un control y, más ancho que su columna, se descentraba. Un test lo comprueba en cada estilo y densidad.
- En la tabla clave/valor, cada fila se reserva entera después de dibujar sus celdas (`Row::end`). Si no, la última celda colocada decide dónde empieza la siguiente fila, y un botón centrado es más bajo que la fila.
- El editor del body ocupa todo el alto que queda en el panel (`CodeEditor::fill_height`), y como mínimo 12 líneas. Lo mismo el mensaje de WebSocket y gRPC. Los dos editores de GraphQL (query y variables) no, para que quepan los dos.
- Escala de interfaz configurable en los ajustes (`Ctrl+,`), que también siguen `Ctrl+=`, `Ctrl+-` y `Ctrl+0`; la escala aumenta el texto con todo lo demás.
- Altura de controles según la densidad y el estilo (`Density::control_height`: la del estilo, 4 puntos menos o 4 más; en el original, 22, 26 o 30). Botones, campos de texto, desplegables y filas del árbol comparten esa altura, así que los campos ya no quedan más bajos que los botones de al lado.
- Tamaños de texto solo desde la forma del estilo (`theme::shape`): en el original, 11 el pequeño, 13 el cuerpo y los botones y 17 los títulos. El del código, según los ajustes.
- Iconos dibujados con líneas (`atoms::Icon`, `IconButton`), nunca caracteres de la fuente: un glifo que falta detiene la interfaz. Nueva colección, abrir, importar, nueva petición y nueva carpeta son iconos con su nombre al pasar el ratón y para lectores de pantalla.
- La acción principal de la pantalla (Send) va rellena con el acento (`atoms::primary_button`). El texto encima es blanco o el fondo, según `theme::on_accent`, con contraste AA comprobado para los seis acentos.
- Estados vacíos (`molecules::empty_state`): sin colección o sin petición abierta, el área principal dice qué falta y ofrece botones para resolverlo, cada uno con su atajo.
- La barra lateral se desliza al mostrarla u ocultarla (`Ctrl+B`) y se puede cerrar o abrir arrastrando su borde. Las ventanas aparecen y desaparecen con un fundido, el de egui.
- Esquinas redondeadas según el estilo (`theme::shape`): en el original, 4 en badges, 6 en botones, campos y paneles, y 10 en ventanas, menús y popups.
- Las ventanas dentro de apifast (ajustes, entornos, cookies…) no usan la barra de título de egui sino la propia (`molecules::window`): el título a la izquierda y una × dibujada a la derecha, la misma que cierra las pestañas, sobre una línea. Se arrastran desde cualquier espacio libre.
- En Linux, apifast dibuja su propia barra de título por defecto. La ventana va sin decoraciones del sistema, y la barra superior hace de barra de título:
  - Arrastrar su espacio libre mueve la ventana y el doble clic la maximiza o la restaura.
  - Siempre tiene minimizar, maximizar (restaurar si ya está maximizada) y cerrar, dibujados. Cerrar pasa por la pregunta de cambios sin guardar.
  - Lleva el nombre de la colección, "Search…" (abre la paleta), el entorno y el menú.
  - Esquinas redondeadas (12 puntos) y sombra, dibujadas por apifast (`chrome::window_frame`). La ventana es transparente y deja alrededor un margen de 12 puntos donde cae la sombra, más tenue sin el foco. Los paneles que llegan a una esquina la redondean igual (`layout::workbench`). Maximizada o a pantalla completa, sin margen ni esquinas.
  - El margen y unos puntos hacia dentro redimensionan la ventana, salvo maximizada. Sin marco, una franja de 6 puntos en los bordes y de 14 en las esquinas.
  - Si el driver no admite ventanas transparentes, egui-wgpu lo avisa y el margen se ve oscuro. `apifast-log` cambia ese aviso por uno que dice cómo volver a la barra del sistema.
  - Todo se pide con comandos de viewport (`StartDrag`, `BeginResize`, `Maximized`…), que winit cumple en Wayland y X11.
  - El ajuste "Draw the title bar in apifast" (Apariencia, `own_title_bar`) vuelve a la barra del sistema en el momento. `main.rs` lo lee antes de abrir la ventana, para que no aparezca primero la otra barra.
  - Con la del sistema, en Wayland es la de Adwaita de winit, con esquinas redondeadas y los botones que pide `org.gnome.desktop.wm.preferences button-layout`. GNOME trae por defecto solo el de cerrar; `gsettings set org.gnome.desktop.wm.preferences button-layout 'appmenu:minimize,maximize,close'` añade los otros dos.
  - En Windows y macOS se mantiene la barra nativa (`chrome::SUPPORTED`) hasta probar allí.
- La ventana lleva su icono (el PNG de 128 px), para los escritorios que no lo toman de la entrada de menú.
- Los colores de método y de estado nunca son el único indicador: siempre van con texto.
- Contraste WCAG AA (4,5:1) en ambos temas de cada estilo, comprobado por un test sobre los tokens de `theme/`: cada color de texto sobre cada fondo, y el texto de los badges sobre su propio tinte. Los placeholders, tenues a propósito, llegan al menos a 2:1.

### Estilos

Un estilo (`theme::Style`) es una familia de aspecto: la paleta clara y la oscura (fondos, color de las barras, bordes, texto, métodos, estados, sintaxis, botones, campos, foco, selección y placeholders) y la forma (radios, tamaños de texto, altura de los controles y fuente). El color de acento y la densidad se aplican encima.

| Estilo | Inspirado en | Fuente | Texto | Acento propio |
|---|---|---|---|---|
| Original (`original`) | apifast | la de egui | 13 pt | azul |
| Ámbar (`amber`) | Bruno: grises planos, selección gris | Inter | 13 pt | ámbar |
| Brasa (`ember`) | Postman: grises neutros | Inter | 12 pt | naranja |

- Los colores de Ámbar salen de los temas de Bruno (`packages/bruno-app/src/themes`, MIT) y los de Brasa de los tokens de diseño de Postman (Aether, en `postmanlabs/schemas`, Apache-2.0). Los colores de método de Brasa son los de la aplicación de Postman. A cada color de texto se le movió solo la luminosidad hasta cumplir AA; por eso el ámbar y el naranja son más oscuros en el tema claro.
- Ámbar se afinó contra capturas de Bruno 4.4 con la misma request, tomadas con Playwright (por CDP, con `--remote-debugging-port` y un perfil temporal) junto con los estilos calculados de cada control: borde de la barra de URL (#333333 y #e5e5e5), selección gris (#26292b y #eaeaea), barras laterales en #f8f8f8 en el tema claro, Send en #e4ae49 en el oscuro y controles de 30 puntos (34 con la densidad cómoda, como su barra de URL).
- egui escribe lo seleccionado (un chip elegido) con el color del foco sobre el de la selección, así que un test exige AA en esa pareja en los estilos con selección propia. Por eso el foco gris de Bruno en claro y el azul de Postman no se usan: el foco es el acento. En el estilo original, el acento sobre su propio tinte se queda en 3,7:1, como estaba antes de los estilos.
- Lo que no se copia es la estructura: pestañas, la barra de URL, las tablas y los paneles siguen siendo los de apifast.
- Los estilos no llevan el nombre ni la marca de esas aplicaciones.
- Inter ([rsms/inter](https://github.com/rsms/inter) 4.1, SIL Open Font License 1.1) va incluida en el binario (`crates/apifast-gui/assets/fonts`, con su licencia). Las fuentes de egui quedan detrás para los caracteres que no tiene.
- `theme::fonts` instala la fuente del estilo y la del código juntas; la pantalla principal la vuelve a instalar cuando cambia cualquiera de las dos.
- Las pruebas de captura dibujan la pantalla principal en cada estilo y tema (`style_<estilo>_<tema>.png`).

## Idiomas

La interfaz está en inglés y en español. Por defecto sigue el idioma del sistema (`LC_ALL`, `LC_MESSAGES` o `LANG`, el primero que tenga valor): `es_CO.UTF-8` muestra el español, y un idioma que apifast no tiene muestra el inglés. En los ajustes (`Ctrl+,`) se puede fijar uno, y la interfaz cambia en el momento; se guarda en `settings.yml` como `language: es` (o `system`). En Windows y macOS esas variables no suelen estar, así que allí hay que elegir el idioma en los ajustes.

Cada idioma es un archivo de `crates/apifast-gui/src/strings/` con el nombre de su código (`en.rs`, `es.rs`; uno regional, `pt_br.rs`). Añadir uno es copiar `en.rs` con el nombre nuevo y traducir sus textos:

- `NAME` es el nombre del idioma en él mismo ("Español"), y así aparece en los ajustes.
- `STRINGS` tiene todos los textos, también los de los errores de las otras capas (`errors`). El compilador rechaza el archivo mientras falte uno.
- Los textos con datos son plantillas: `"History of {name}"` se traduce `"Historial de {name}"`, en el orden que pida el idioma, sin cambiar los nombres entre llaves. Una prueba comprueba que cada idioma tiene, en cada texto, los mismos `{marcadores}` que el inglés y ningún texto vacío.
- Los textos con un número son plurales: `Plural::two("{n} file", "{n} files")`, con la forma de uno y la del resto. `plural_rule` dice qué forma toma cada número; `PluralRule::ONE_OTHER` vale para el inglés, el español y muchos más. Un idioma con más formas (polaco, ruso, árabe) escribe su regla, `PluralRule(|n| …)`, y usa las cuatro formas de `Plural`.

No hay que registrarlo en ningún otro sitio: el script de compilación de `apifast-gui` lista los archivos de esa carpeta. `cargo fmt` no llega a ellos, así que se formatean con `rustfmt --edition 2024 crates/apifast-gui/src/strings/*.rs` (el CI lo comprueba).

### Errores y avisos de las otras capas

Las capas que no son la interfaz (la aplicación, el dominio, la red, la bóveda, los importadores, git) no devuelven frases: devuelven un error con sus datos, como `Invalid::EnvironmentExists("dev")` o `ImportNote::SettingNotKept("timeout")`. Su `Display` lo dice en inglés, para la línea de comandos y los informes. La interfaz lo dice otra vez en su idioma (`apifast-gui/src/messages.rs`), con las plantillas de `errors` de cada archivo de idioma: "ya existe un entorno llamado `dev`". El núcleo de la interfaz sabe el idioma (`Command::Language`) y dice en él los errores que publica.

- Una prueba comprueba que, en inglés, cada error dice exactamente lo que dice su `Display`: la plantilla inglesa no se separa del original.
- Un error añadido después, que la interfaz todavía no conoce, se muestra en inglés, con su `Display`.
- Lo que dicen dentro de un error el sistema o una biblioteca (un error de E/S, el motivo de un analizador YAML o JSON, lo que respondió un servidor, lo que dijo gix) queda como lo dicen.
- El historial guarda el error de un envío fallido en inglés: es un dato, y no cambia de idioma.

Lo que no está traducido todavía:

- Los resultados de las aserciones ("expected eq 201, got 200") y los fallos de los scripts. Se guardan como texto, enmascarado para no mostrar secretos, y van a los informes JUnit y JSON.
- Algunos detalles internos que llegan como texto: los errores del almacén de respuestas, de los archivos de datos del runner y de la clave de colección.
- La línea de comandos, que queda en inglés, como `git` o `cargo`.

## Organización del código de la interfaz

- La interfaz no guarda el modelo. Guarda identificadores, borradores de edición y vistas.
- Cada panel es un módulo con su estado propio y una función de dibujo.
- Las acciones del usuario se convierten en comandos que se envían al núcleo; la interfaz nunca hace entrada/salida.
- El núcleo publica instantáneas inmutables del estado y pide el repintado.

### Componentes: atomic design

`apifast-gui` organiza sus componentes con atomic design, adaptado al modo inmediato de egui. En egui no hay un árbol de componentes que persista entre frames: un componente es una función o un struct que dibuja y devuelve una `egui::Response`, y el estado vive en el modelo de la aplicación, no dentro del componente.

| Nivel | Carpeta | Forma en egui | Ejemplos |
|---|---|---|---|
| Tokens | `theme/` | Constantes y funciones que construyen `egui::Style` y `Visuals` | Colores por método HTTP, por estado y por entorno; espaciados; radios; tipografías |
| Átomos | `atoms/` | Structs que implementan `egui::Widget`: `ui.add(MethodBadge::new(&method))` | Badge de método, chip de estado, botón con icono, campo con resaltado de `{{variables}}` |
| Moléculas | `molecules/` | Funciones o structs que combinan átomos y reciben `&mut` solo de su parte del estado | Fila clave/valor con checkbox, método + URL, selector de entorno |
| Organismos | `organisms/` | Componentes con lógica propia que **devuelven eventos** en lugar de modificar el modelo | Tabla clave/valor, árbol de la colección, pestañas de request, visor de respuesta |
| Plantillas | `layout/` | La disposición de paneles (`SidePanel`, `TopBottomPanel`, `CentralPanel`) | Barra lateral, editor y respuesta |
| Pantallas | `screens/` | La plantilla con datos reales y la traducción de eventos a comandos del núcleo | Ventana principal, pantalla inicial |

Reglas:

- **Los colores y medidas salen solo de `theme/`.** Ningún componente escribe un color o un espaciado a mano, así los temas claro y oscuro son un cambio de valores.
- **Los organismos devuelven eventos** (`HeaderEdited`, `RowRemoved`, `RequestSelected`...). La pantalla los traduce a comandos del núcleo. Ningún componente hace entrada/salida ni conoce los puertos.
- **Los textos visibles llegan ya traducidos** como parámetros; los componentes no eligen idioma.
- **Coste por frame:** todo se ejecuta en cada frame, así que los átomos no asignan memoria ni formatean texto si no cambió. Los organismos de listas largas (árbol, visor de respuesta) dibujan solo lo visible.
- **Sin abstraer de más:** un componente se crea cuando se repite o tiene reglas propias. Un envoltorio de `ui.label()` sin nada más no es un átomo.

Herramientas:

- **Galería de componentes:** un binario de desarrollo (`cargo run -p apifast-gui --example gallery`) muestra cada átomo, molécula y organismo en todos sus estados y en ambos temas, como Storybook. Cada componente nuevo se añade a la galería.
- **Pruebas por componente** con `egui_kittest` (de la misma versión que egui): interacción simulada (pulsar, escribir, navegar con teclado) y consultas al árbol de accesibilidad, sin levantar la aplicación entera ni necesitar GPU.

Trampa conocida: `ui.set_visuals(..)` compila, pero a través de `Deref<Target = Context>` cambia el tema de toda la aplicación desde el frame siguiente. Para una zona se usa `*ui.visuals_mut() = ..`. `clippy.toml` prohíbe `Context::set_visuals`.

Más detalles de rendimiento en [rendimiento y memoria](10-rendimiento-y-memoria.md).

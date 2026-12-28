# Historial de cambios

Generado por `cargo xtask version` a partir de los archivos de `.changeset/`. La versión en inglés es [CHANGELOG.md](CHANGELOG.md).

## 0.4.10 (2026-12-28)

### Correcciones

- Comprimir ahora pregunta primero: el nombre del archivo, el formato (ZIP, 7z o TAR.GZ, con TAR, TAR.ZST, TAR.BZ2 y TAR.XZ en los ajustes avanzados), el nivel de compresión y, donde el formato lo admite, una contraseña (ZIP y 7z; 7z también puede cifrar los nombres de archivo), la división en volúmenes (ZIP y 7z) y una prueba de integridad que vuelve a leer el archivo terminado antes de publicarlo. TAR.XZ, TAR.BZ2 y TAR.ZST ahora se crean y se leen en el propio Tetra en lugar de a través de la libarchive de Windows, los archivos TAR.LZ4 y TAR.BR y los conjuntos divididos de todos los formatos se abren como carpetas, y nombres como .cbz, .cbt, .cb7, .cbr, .epub, .jar y .apk se reconocen como los archivos que son; un EPUB sigue mostrando su portada en la vista previa. El progreso muestra el porcentaje, el tiempo restante y la velocidad, y puede pausarse.
- Muchas correcciones pequeñas: las carpetas FTP listan su contenido en vez de sí mismas, las copias hacia y desde servidores y teléfonos conservan su fecha de modificación, y soltar archivos desde un gestor de archivos ya no congela todas las ventanas mientras se extraen (también se toman los archivos que un programa solo deja mover). En la vista de columnas, los elementos de la columna superior tienen su propio menú contextual, cuadro de renombrar y comandos de teclado, y una unidad allí tiene su menú de la barra lateral. Inicio y otras páginas fijadas vuelven como página, una pestaña en Descargas u otra carpeta propia muestra el icono de esa carpeta, y una pestaña deja una carpeta cuyo superior se borró en otro sitio. Windows Terminal se inicia por su alias de ejecución, un servidor de impresión se entrega al Explorador, las carpetas de teléfono y servidor se abren en una ventana nueva, y desinstalar sin el archivo del programa devuelve todos los verbos de carpeta. La barra lateral contraída muestra un lugar sin letra de unidad como su icono, la carpeta actual se desplaza a la vista también bajo Red, Tab tras un nombre de carpeta completo en la barra de ruta entra en ella, las carpetas mixtas quedan en un grupo al agrupar por tamaño, Mayús+Retroceso borra en cuadros de texto, arrastrar fuera del cuadro de renombrar conserva el lugar en el nombre, y los atajos se vuelven a asignar cuando cambia la distribución del teclado. Las imágenes pequeñas se muestran a su tamaño en el panel de vista previa, los números de fila de la hoja quedan junto a sus filas al final, los interruptores, las teclas y el informe de problemas se leen bajo el ratón, una fila de menú fijada conserva su tecla de acceso, y el menú principal no dice nada donde no tiene otros elementos.
- Una unidad que sigue el indexador de búsqueda se puede expulsar de nuevo. Los archivos RAR con contraseña ya no se escriben como contenido ilegible ni se anuncian como dañados: Tetra dice que no puede desbloquearlos o leerlos y ofrece otro programa. Una composición IME se queda en el campo donde empezó, así que no puede borrar un nombre que se está renombrando. Los nombres FTP se leen en la página de códigos del sistema, y los archivos de servidores que rechazan rutas se vuelven a abrir. Reintentar como administrador solo repite lo rechazado, un corte que falló en parte sigue cortado para el resto, y pegar desde un cable de enlace funciona. Además: Propiedades también se abre con el Alt derecho (AltGr), los submenús fijados conservan su flecha, los lugares de la barra lateral y las pistas de ajustes siguen el cambio de idioma, ningún tooltip tapa donde se acaba de soltar algo, el ajuste de rueda «una pantalla» desplaza una pantalla, las pestañas Inicio/Ajustes arrastradas muestran su icono, la columna de ubicación original de la Papelera se queda al ensancharla, las imágenes de fondo usan menos memoria, el espacio de ancho completo previsualiza, Tab puede ser un atajo, los caracteres de código Alt no pitan, los tooltips llegan a los lectores de pantalla, renombrar sobre fotos muestra el nombre entero, los favoritos siempre se pueden quitar desde su menú, el ajuste Win+E se llama como funciona, y los accesos directos nuevos siguen los ajustes de nombres del Explorador.
- Una ronda de correcciones: el índice de búsqueda ya no se reconstruye una y otra vez mientras cambian los archivos, el estante conserva todo lo que se pone en él (sin importar cuánto), y subir a un servidor FTP que hace pausas ya no envía partes del archivo dos veces. La Papelera se puede ordenar desde un botón Ordenar en su barra de comandos, arrastrar un cuadro de selección funciona desde el espacio en blanco de una fila, y su menú contextual dibuja Cortar correctamente. El icono de la bandeja vuelve tras reiniciar el Explorador, una unidad desconectada mientras se conectaba ya no deja una fila atascada, y el botón de operaciones ahora también se muestra en Inicio, Configuración y las demás páginas. Los tamaños en los detalles son tan grandes como el resto del texto, cambiar el nombre justo después de Seleccionar todo funciona, y la vista de cada carpeta se recuerda sin límite. Las fotos HEIC, JPEG XL y raw de cámara se muestran en los iconos de carpeta, los iconos propios de los programas en las unidades de red, un PDF que Tetra no puede leer muestra la miniatura que hizo otro programa, y el ayudante de miniaturas arranca de una segunda manera si la primera falla. Las contraseñas de zip también se prueban en las páginas de códigos del sistema, los archivos excluidos de la sincronización en la nube ya no llevan una marca verde, y ningún proceso ayudante puede mantener bloqueado un archivo abierto.
- Las imágenes ahora se abren en el visor propio de Tetra: «Abrir en Tetra» en la vista previa y Quick Look abre una ventana dedicada con rotación, volteo, presentación, tira de miniaturas, animación GIF/WebP, zoom centrado en el cursor y precarga rápida de vecinos. La nueva página Ajustes › Abrir archivos elige, por tipo (PDF, Markdown, imágenes incluido RAW de cámara), si un doble clic abre el visor de Tetra, la aplicación predeterminada de Windows o un programa que nombres; el valor predeterminado mantiene el comportamiento actual y no cambia los programas predeterminados de Windows.
- Correcciones de la aceleración del visor de imágenes tras una revisión adversarial: agrandar la ventana ya no bloquea la decodificación completa al acercar, las fotos guardadas en una ventana menor se mejoran al mostrarse en una mayor, acercar mientras se muestra la vista previa EXIF mantiene el mismo aumento cuando llega la foto, las miniaturas y la decodificación completa vuelven a ser exactas en vez de menores de lo pedido, una cabecera de vista previa EXIF manipulada no puede forzar una asignación enorme y el trabajo en cola obsoleto nunca lee un marcador de nube sin pedirlo
- El visor de imágenes es mucho más rápido: la vista previa incrustada del JPEG se muestra mientras la imagen se decodifica, las fotos se decodifican cerca del tamaño de la ventana en vez de enteras, se conservan muchos más vecinos decodificados (según la memoria, descartando primero los más lejanos) y pasar rápido ya no deja decodificaciones de imágenes saltadas ni decodifica dos veces el mismo archivo
- Comprobación de bloqueo: el menú contextual de un archivo o carpeta puede listar los programas que lo tienen abierto (nombre, EXE, PID, usuario, ruta bloqueada). Puede actualizar, buscar de nuevo como administrador, finalizar una tarea (la fila de Tetra solo cierra la vista previa; los procesos del sistema siguen deshabilitados) o, en Avanzado, cerrar a la fuerza solo los identificadores. Finalizar y eliminar pregunta primero y luego mueve los elementos a la Papelera. Si eliminar o cambiar el nombre falla porque algo lo tiene en uso, se muestran esos programas, con Cancelar y Comprobar bloqueo; cuando ya no hay titulares, se reintenta el borrado o el cambio de nombre original.
- Markdown ahora usa el ancho completo por defecto, como en PoitoMark2: el ajuste «Mostrar el cuerpo a ancho completo» (activado por defecto), la tecla F7 y el botón de la barra del visor de Markdown cambian entre ancho completo y la tarjeta centrada de 840px. Quick Look sigue el mismo ajuste.
- Markdown ahora se lee exactamente como en el modo de vista de PoitoMark2, en claro y oscuro: los mismos encabezados con chevrones de plegado, listas y casillas, citas y avisos, bloques de código con su etiqueta de lenguaje y botón de copiar, tablas y columna de página. La vista previa y Quick Look lo muestran igual, y «Abrir en Tetra» abre el visor Markdown propio de Tetra con zoom, búsqueda, selección de texto y recarga automática al cambiar el archivo.
- Ctrl+rueda en el visor de Markdown ahora amplía en la dirección correcta: hacia arriba acerca, hacia abajo aleja, como en el resto de Tetra.
- El canal de actualización Nightly desaparece: en Ajustes solo quedan Stable y RC. Una elección Nightly guardada pasa a RC, así que esas instalaciones siguen recibiendo actualizaciones.
- Las barras de desplazamiento son más fáciles de agarrar: el pulgar es más ancho en todas partes y está un poco más hacia dentro, así que arrastrarlo ya no se convierte en redimensionar la ventana o la tarjeta de Quick Look. Las ventanas del visor de Markdown y PDF ahora también muestran barras de desplazamiento. El puntero sobre una barra es una flecha, no la I de texto.
- Corregido: los archivos de este disco mostraban una marca de nube en los resultados de la búsqueda en subcarpetas, lo que también bloqueaba su vista previa. La marca de solo en línea del índice ahora se comprueba en el propio archivo, como en la búsqueda de «Este equipo».
- Salir justo después de abrir, cerrar o mover una pestaña ya no pierde ese cambio: las pestañas abiertas al salir se guardan tal como están entonces y la sesión se escribe antes de que termine el proceso, sin competir con un límite de cierre de 200 ms
- Al arrastrar una pestaña hasta el borde de un panel, ahora se tiñe exactamente la mitad del panel donde se abrirá el nuevo, en lugar de un rectángulo desplazado a la derecha y hacia abajo
- Tetra ahora se inicia de forma predeterminada con las pestañas de la última sesión: los ajustes existentes se restablecen una vez a «Últimas pestañas» (Ajustes › Inicio › Las ventanas nuevas se abren en) al actualizar, y los ajustes preestablecidos de la página de bienvenida ya no lo cambian. Elegir otro inicio después en Ajustes se mantiene
- Nitidez del texto (Configuración › Apariencia): elija cómo se dibuja cada letra — Predeterminada, Nítida (glifos ajustados a píxeles enteros con el espaciado habitual) o Como el Explorador de archivos (su ajuste y espaciado) — y el grosor del texto normal: Normal (400), Un poco más grueso (450) o Medio (500). Una frase de vista previa muestra el cambio al instante, incluidos los menús, sin reiniciar. Los valores predeterminados mantienen el aspecto actual.
- El grosor estándar del texto ahora es 450 (Configuración › Apariencia › Nitidez del texto): las opciones son Un poco más fino (400), Estándar (450) y Un poco más grueso (500), y los ajustes existentes pasan una vez al estándar. Volver a elegir 400 después se mantiene.
- Refuerzo de los visores de Markdown, imágenes y PDF tras una revisión adversarial: el Markdown muy anidado ya no bloquea el analizador, el visor de Markdown lee con un límite estricto de tamaño y muestra bien archivos UTF-16 y de codificación antigua. La recarga automática ya no acumula trabajos ni pierde texturas; las imágenes de la carpeta están limitadas y no pueden salir de ella mediante enlaces. El visor de imágenes rechaza SVG que referencian archivos externos, no descarga marcadores de nube ni muestra vecinos ocultos al precargar, borra una imagen fallida en vez de mostrar la anterior con el nombre nuevo, limita su caché de miniaturas y ajusta panorámicas completas. El visor de PDF dibuja una página cada vez (gana el zoom más reciente), limita el texto extraído y los resultados de búsqueda, lee con límite estricto, extrae texto solo al buscar y distingue cargando, error y sin resultados.
- Los archivos XAML ahora se previsualizan como texto, junto con los demás archivos de código y proyecto con forma XML (axml, csproj, props, targets, config, storyboard, xib, plist y similares). Un archivo con una extensión que Tetra no conoce también se previsualiza si su contenido es texto plano.

## 0.4.9 (2026-12-25)

### Correcciones

- Comprimir, extraer, o copiar o mover desde un archivo a un lugar donde solo los administradores pueden escribir (`C:\`, Program Files) ahora pide permiso antes de empezar, en lugar de fallar.
- Muchas correcciones y pequeñas mejoras: una actualización que necesita derechos de administrador lo dice y ofrece actualizar como administrador; los programas y accesos directos se pueden arrastrar a los favoritos; un comando puede tener varias teclas de acceso directo; un valor de configuración dañado ya no restablece todos los ajustes; los scripts (.py, .vbs, .js...) se pueden soltar en una carpeta para ejecutarse allí; al extraer en la propia carpeta se pregunta por los nombres ya ocupados (Conservar ambos, Reemplazar, Omitir) en lugar de omitirlos en silencio, y una contraseña escrita tras cambiar de carpeta sigue extrayendo donde se pidió; los resultados de búsqueda se pueden renombrar en el sitio; el Visor de fotos de Windows recorre las fotos en el orden de la vista; mientras un menú está abierto, el teclado actúa sobre el menú, no sobre la lista de detrás; fijar uno de dos comandos con el mismo nombre ya no desfija el otro; el botón «+» dice lo que hace; una pestaña reabierta conserva su historial de Atrás y Adelante; «Nueva carpeta» permanece en la barra de herramientas mientras hay elementos seleccionados; en Vista rápida, Seleccionar todo toma el texto mostrado; los lectores de pantalla leen las fechas como las muestra el ajuste de fecha; el icono de un programa o acceso directo llena su mosaico en la vista Fotos; la Papelera dice cuántos elementos no se pudieron leer; una unidad de red que Windows recuerda pero no ha conectado aparece como no conectada y se conecta al abrirla; y una dirección sin servidor no recibe sugerencias.
- Las carpetas muestran su propio icono en todas partes, la búsqueda de una pestaña vuelve con la pestaña y la lista puede mostrar columnas de duración y tasa de bits para música y vídeo. Quick Look pasa al siguiente archivo con las teclas de flecha, con el tacto se pueden arrastrar archivos a otros programas y seleccionar deslizando, y «Pegar acceso directo» se suma al menú de carpeta. Los servidores SFTP que solo pueden firmar con el antiguo SHA-1 se rechazan hasta que los permita, una carpeta en una unidad que Tetra no puede ver se queda en el Explorador y la Papelera avisa en su propia línea cuando algunos elementos no se pudieron leer.
- Una ronda de correcciones de Arke 0.15.0: vigilar una carpeta de red ya no arriesga una pantalla azul, un repositorio cuyos registros apuntan a un servidor ya no se sigue hasta allí, la configuración importada muestra los programas que ejecutaría antes de aplicar ninguno, los archivos virtuales pegados ya no se cortan en silencio, y un archivo de configuración, estante, vistas de carpeta, historial de búsqueda, sesión o etiquetas que no se puede leer se copia aparte en vez de sobrescribirse: las entradas de una versión posterior se conservan tal cual. Las etiquetas cambiadas justo antes de salir se guardan, Mayús+Supr en un cuadro de texto ya no llega a la lista de archivos, un punto y coma en una ruta ya no termina un comando de Windows Terminal, Win+E vuelve a abrir el Explorador tras desactivar el controlador de carpetas, mantener Intro ya no repite la apertura, seleccionar todo en una vista previa larga copia de verdad todo, un zip parcial restante ya no detiene la siguiente compresión, el árbol de la barra lateral muestra sus primeras carpetas por nombre, los nombres de pestañas fijadas sobreviven a un arrastre cancelado, las columnas de lista dejan sitio para las marcas de estado, y Ctrl+T se llama según lo que hace el botón «+».
- Al convertir ahora se pueden ajustar los detalles de imágenes a PDF y de páginas de PDF a imágenes: varias imágenes pueden convertirse en un solo PDF (tamaño de página, orientación, ajuste, margen y calidad), y las páginas de un PDF pueden convertirse en archivos PNG, JPEG, WebP o TIFF a hasta 600 dpi, con intervalo de páginas y una carpeta opcional con el nombre del documento.

## 0.4.8 (2026-12-24)

### Correcciones

- En el visor de PDF de Tetra, la rueda del ratón ahora pasa las páginas (una página ampliada primero se desplaza y al llegar al final pasa de página). Ctrl+rueda amplía alrededor del puntero, y el gesto de pinza del panel táctil también amplía.
- Los nombres largos de los mosaicos se parten letra por letra y llenan las dos líneas. El que aun así se corta se muestra entero cuando el puntero descansa sobre él.

## 0.4.7 (2026-12-24)

### Correcciones

- La búsqueda de todo el PC se mantiene al día sin reconstruir el índice: cada unidad tiene el suyo y los cambios se aplican al momento. En Configuración › Búsqueda se puede volver a incluir una exclusión predeterminada o excluir varias carpetas muy activas a la vez.
- Los PDF ahora se pueden abrir formalmente, no solo previsualizar: el panel de vista previa y Quick Look muestran los botones «Abrir en Tetra» y «Abrir con la aplicación predeterminada». El visor de PDF propio de Tetra pasa páginas, amplía, selecciona y copia texto y busca texto con Ctrl+F; el otro botón entrega el archivo a la aplicación asociada a los PDF.
- Los vídeos también se convierten desde el menú contextual: MP4, MOV, MKV y WebM a MP4, un GIF animado o un WebP animado, junto al original. Mayús+clic ajusta la calidad y la escala.

## 0.4.6 (2026-12-23)

### Correcciones

- La búsqueda ahora coincide con una sílaba coreana aún en composición, las miniaturas de red se crean para archivos de cualquier tamaño (incluidos documentos grandes de Office), los tamaños de carpeta cuentan carpetas de más de 260 caracteres y elegir de nuevo la columna ordenada invierte el orden. La búsqueda en subcarpetas, los tamaños, las miniaturas y la sesión también usan menos memoria y escriben menos en disco
- Las carpetas siguen abriéndose en Tetra si su exe se mueve o renombra mientras se ejecuta, y una copia no instalada devuelve las carpetas al Explorador al salir; al renombrar a un nombre ya usado se pregunta qué hacer, las rutas largas se mueven y deshacen bien, y el registro ya no guarda rutas ni nombres de archivo
- Muchas correcciones de Arke 0.14.2: las ventanas se reabren donde estaban, las ventanas ocultas vuelven a responder, las ventanas emergentes se abren en el monitor correcto, Enter en una lista de ajustes ya no falla, las miniaturas por red esperan a las copias y usan una sola copia de los decodificadores de imágenes, la GPU se libera mientras el usuario está ausente, el doble clic en la barra de título sigue la regla del sistema, una carpeta se abre en una sola pestaña, la Papelera sigue sus carpetas y una línea de estado se puede leer en voz alta
- Los archivos recientes de Inicio ahora tienen pestañas pequeñas: Usados recientemente, Modificados recientemente y Autoguardado, que enumera los archivos de autorrecuperación y sin guardar de Office (Excel, PowerPoint, Word) para encontrarlos fácilmente
- Haz clic derecho en una imagen y elige Convertir para guardar un JPEG, PNG, WebP, AVIF, JPEG XL, TIFF, BMP, GIF, ICO, QOI o PDF junto al original. Mayús+clic ajusta la calidad y la escala

## 0.4.5 (2026-12-22)

### Correcciones

- Cuando Tetra tiene un error inesperado y debe cerrarse, ahora muestra un diálogo con el motivo y dónde se registraron los detalles, en lugar de desaparecer en silencio; el mensaje se puede copiar para un informe del problema

## 0.4.4 (2026-12-22)

### Correcciones

- La insignia de Git/SVN para un elemento modificado ahora es un círculo ámbar con un lápiz en lugar de un signo de exclamación rojo, que parecía un error; el rojo y el signo de exclamación quedan para los elementos ausentes y en conflicto

## 0.4.3 (2026-12-22)

### Correcciones

- Los archivos locales con el atributo sin conexión ya no se muestran como solo en línea en la búsqueda en todo el PC (y su vista previa vuelve a funcionar): ese bit por sí solo no crea un marcador de nube, solo cuenta con un punto de reanálisis al lado, y los resultados vuelven a comprobar la marca con el archivo tal como está ahora

## 0.4.2 (2026-12-21)

### Correcciones

- Las vistas previas de PDF se dibujan en la aplicación. El texto de un PDF se puede seleccionar y copiar, y Ctrl+F lo busca mientras hay un PDF en pantalla.
- Las insignias de Git y SVN ya no quedan obsoletas: un cambio hecho mientras se leían los estados (o un conflicto resuelto en otro cliente) podía dejar la insignia anterior, como × en un elemento que ahora solo está modificado o añadido

## 0.4.1 (2026-12-21)

### Correcciones

- Marcar archivos de OneDrive como «Mantener siempre en este dispositivo» (o liberar espacio) ahora actualiza su marca de nube en la lista sin pulsar F5
- Abrir varios archivos de carpetas distintas a la vez, como resultados de búsqueda, ahora los entrega juntos a su programa, para que un reproductor los reciba como una sola lista en vez de uno tras otro (#1979)
- Los elementos de «Enviar a», como «Dispositivo Bluetooth», «Destinatario de correo» y accesos directos propios de aplicaciones, ahora hacen su trabajo en vez de no hacer nada (#1877)
- Eliminar, mover o copiar decenas de miles de archivos ya no congela Tetra durante segundos al terminar (8 s con 20 000 archivos), y la operación misma termina antes
- Un servidor WebDAV tras un proxy inverso ya no lista su propia carpeta como un elemento dentro de sí misma, un servidor que rechaza una petición ya no dice «existe un elemento con el mismo nombre» y el registro ya no muestra el nombre de usuario en la dirección de una ubicación (#1991)
- Los archivos que eliminas ahora aparecen de inmediato en una pestaña abierta de la Papelera de reciclaje, incluso mientras aún se está cargando (#1881)
- La barra de progreso de una eliminación permanente ahora sigue avanzando hasta el final en vez de detenerse en medio de una carpeta grande
- Los servidores FTP que no necesitan inicio de sesión y saludan la conexión con «230 Ready!» ahora se conectan en vez de fallar con un error del servidor (#2071)
- Copiar un archivo nuevo a un servidor FTP que responde de forma extraña sobre nombres que no existen ya no falla con «un elemento con ese nombre apareció entretanto» (#2074)
- Las carpetas en un servidor WebDAV que responde a una dirección de carpeta sin su barra final con una redirección se pueden abrir, mover y eliminar de nuevo (#2094)
- Una imagen de disco expulsada desde un programa de unidad virtual ya no deja su letra de unidad en la barra lateral y en Inicio (#2111)
- Cuando Win+E abre el Explorador de archivos porque un programa ejecutándose como administrador, como un juego, está al frente, el informe de problemas ahora lo dice (#1915)
- Los archivos pegados desde otro equipo mediante una herramienta para compartir teclado y ratón ahora le dicen a la herramienta que se pegaron, como hace el Explorador de archivos, y Cancelar detiene un pegado que aún espera a la herramienta (#1705)
- Escritorio, Descargas y las demás carpetas de usuario que moviste a otra unidad conservan sus nombres e iconos en la lista, la barra de ruta y los títulos de pestaña (#1820)
- Los nombres de entradas de archivo con saltos de línea u otros caracteres de control se muestran en una línea en la vista previa en lugar de romper el diseño
- Las ventanas de la cesta de archivos y de vigilancia de carpetas ahora se abren centradas en el monitor donde está Tetra
- Los archivos copiados en Tetra ya no hacen esperar a otros programas en el portapapeles después de cerrar las ventanas de Tetra, lo que podía impedir copiar archivos desde una sesión de Escritorio remoto
- Arrastrar un rectángulo de selección con Ctrl ahora invierte la selección de los elementos que alcanza, como en el Explorador, en lugar de solo añadirlos
- Una unidad de red asignada que no está conectada vuelve a aparecer sea cual sea el programa que la ofrece (como una unidad SSHFS), igual que en el Explorador de archivos, y al abrirla se reconecta
- Al expulsar una unidad de disco ahora se dice que el disco fue expulsado en lugar de "se puede quitar con seguridad"
- Mostrar una copia de seguridad de ajustes exportada ahora abre su carpeta en una pestaña nueva (o trae al frente la que ya está) y deja Ajustes abierto
- Abrir de nuevo un acceso directo a una carpeta desde fuera de Tetra ahora trae al frente la pestaña que ya muestra su destino en lugar de abrir una pestaña nueva cada vez
- El árbol de carpetas ahora también sigue la carpeta abierta en una unidad asignada mostrada en Red, una vez cargada la unidad
- Con el clic simple activado, señalar uno de varios archivos seleccionados ya no reduce la selección a ese, así que puedes arrastrarlos todos juntos
- Pulsa F1 o elige Ayuda en el menú de engranaje para abrir la nueva ayuda HTML, con índice y capturas
- La ventana de candidatos del método de entrada se muestra junto al texto que se escribe en cada cuadro de texto, incluido el de renombrar en la lista de archivos, y el método de entrada permanece activado en un cuadro de texto mientras tiene el teclado
- La búsqueda en todo el equipo sigue funcionando con un servicio de búsqueda instalado más antiguo: Tetra y el servicio ahora acuerdan una versión del protocolo en lugar de desconectarse cuando difieren
- La búsqueda en todo el equipo ya no se queda en «actualizando» cuando una unidad tarda demasiado en responder mientras se empieza a vigilar sus cambios
- Copiar archivos cuya ruta supera los 260 caracteres ya no falla con «ruta demasiado larga» en unidades donde Tetra no usa su copia rápida
- "Abrir en una pestaña nueva" en un menú ahora abre la pestaña detrás de la actual, como Ctrl+clic, en lugar de cambiar a ella
- En Propiedades de una carpeta, Tab ahora llega a la barra de «dónde va el espacio» y a cada una de las carpetas más grandes, y un lector de pantalla las lee
- Borrar en Vista rápida ahora siempre pasa al siguiente elemento (o al anterior al final) en lugar de cerrarse
- Pellizcar en el panel táctil ahora amplía las imágenes de Vista rápida suavemente en lugar de por pasos
- En una ventana estrecha, las columnas de la Papelera ya no aplastan la columna Nombre; la columna de ubicación original se oculta hasta que hay sitio para ambas
- Las esquinas superiores de la ventana son más fáciles de agarrar al cambiar su tamaño
- Las búsquedas guardadas (`.search-ms`), como las de la carpeta Saved Searches de Phone Link, ahora se abren como en el Explorador de archivos en lugar de no poder listarse en Tetra
- Pulsar dos veces rápidamente el botón lateral de retroceso o avance del ratón ahora avanza un paso por pulsación en lugar de tres pasos por dos pulsaciones
- El tamaño en disco de una carpeta ahora coincide con Propiedades de Windows para los archivos comprimidos por Windows (Compact OS) y para los archivos comprimidos contados desde la tabla de archivos de la unidad
- El tamaño en disco de una carpeta en Propiedades ahora cuenta los archivos comprimidos como almacenados incluso con la búsqueda en todo el equipo activada: la primera respuesta aparece al instante y el tamaño se corrige un momento después si difiere
- El canal de actualizaciones estable ya no ofrece versiones preliminares, aunque su versión no tenga sufijo de versión preliminar
- Una actualización que falla a mitad, por ejemplo cuando un programa de seguridad se lleva la nueva versión, ya no deja ausente el archivo del programa de Tetra, lo que hacía que el Explorador respondiera a cada carpeta con «Clase no registrada»
- Win+E, las carpetas de otras aplicaciones y volver a iniciar Tetra ya no cambian a una ventana de Tetra en otro escritorio virtual: usan una ventana en el escritorio actual o abren una nueva allí
- La búsqueda en este equipo ya no indexa por su cuenta las unidades WebDAV (como una biblioteca de SharePoint), así que dejan de desconectarse; aún puede añadir una a la búsqueda a mano
- Al cerrar una ventana, se liberan sus gráficos, gestos del panel táctil y compatibilidad con lectores de pantalla mientras la ventana aún existe, en el orden que Windows espera, lo que probablemente era lo que a veces dejaba Tetra sin respuesta tras cerrar su última ventana; si vuelve a ocurrir, el registro dice en qué paso
- El zoom con Ctrl+rueda y con pellizco ahora pasa por la vista Lista entre Detalles y los tamaños de icono, en lugar de saltar directamente a iconos pequeños

## 0.4.0 (2026-12-20)

### Funciones nuevas

- Los archivos comprimidos (zip, 7z, rar, tar y similares) se abren como carpetas: un doble clic entra en ellos, salvo que otro programa sea el predeterminado para el tipo, y «Abrir como carpeta» en el menú siempre lo hace (#515)
- `tetra.exe pack.zip` y un tipo que se abre con Tetra entran en el archivo comprimido, y con «Abrir carpetas en Tetra» activado, también un archivo que otro programa abre como carpeta (#1063)
- Dentro de un zip, la vista Detalles también muestra el tamaño comprimido y la proporción de cada archivo, y en cualquier archivo comprimido un candado marca lo que necesita la contraseña (#515)
- Dentro de un archivo comprimido, Propiedades muestra su tamaño comprimido, el método y la suma de comprobación, y «Extraer» en la barra de herramientas y el menú extrae todo junto al archivo (#515)
- Un zip se puede cambiar como una carpeta: pegar en él, soltar archivos dentro o directamente sobre su icono, sacar elementos, renombrar, eliminar y crear carpetas nuevas, con Ctrl+Z para deshacer. El zip antiguo solo se reemplaza cuando el nuevo está completo (#515) (#1490)
- Añada un servidor FTP como ubicación de red: explórelo, copie archivos, cree carpetas, cambie nombres y elimine, con nombres en UTF-8 o GBK; Tetra pregunta antes de enviar la contraseña y los archivos sin cifrar (#1169)
- Los archivos extraídos de un archivo comprimido descargado conservan la marca de descarga, como en el Explorador de archivos, así que Windows sigue preguntando antes de ejecutar un programa de él
- Ahora se pueden copiar y mover archivos y carpetas a teléfonos, lectores de libros electrónicos y otros dispositivos conectados por USB, pegándolos o soltándolos, como en el Explorador (#737, #913)
- En un teléfono u otro dispositivo se pueden eliminar archivos y carpetas (para siempre, tras preguntar), renombrarlos y moverlos entre sus carpetas, y crear carpetas nuevas, en la medida en que el dispositivo lo permite (#737, #607)
- Un dispositivo en el que no se puede escribir, como un iPhone, una cámara o una tarjeta de memoria bloqueada, ya no acepta una suelta para fallar después: los menús no ofrecen lo que no puede hacer, y soltar sobre él lo dice al instante (#737)
- Una copia a un dispositivo sin espacio libre suficiente se rechaza antes de empezar, un archivo movido deja su sitio solo cuando su copia está completa, y un archivo cortado a medias (cancelado, cable retirado, pantalla bloqueada) se elimina del dispositivo, o se nombra cuando no se puede (#737)

### Correcciones

- Un archivo comprimido abierto como carpeta tiene el mismo icono en su pestaña, los favoritos, Inicio y la barra de ruta que en la lista de archivos
- Un archivo de un archivo comprimido que dos cosas piden en el mismo momento se extrae una vez, no dos
- Una copia entre carpetas de un teléfono aparece al instante, y un movimiento que un teléfono rechaza lo dice en lugar de parecer hecho
- Eliminar una carpeta o un archivo creado con Tetra en un teléfono ya no deja el teléfono sin responder durante minutos
- Una dirección FTP escrita en la barra de direcciones con su contraseña, como `ftp://user:password@host`, inicia sesión con ella, como el Explorador de archivos; la contraseña se usa solo en esta sesión y nunca aparece en la ruta, las pestañas ni el historial (#1169)
- Soltar archivos sobre una carpeta o un zip de la barra de favoritos los pone dentro; solo al soltarlos en sus bordes se añade una carpeta a los favoritos junto a él

## 0.3.0 (2026-12-19)

### Funciones nuevas

- Una carpeta dentro de una carpeta agrupada ya no se agrupa por ello: la agrupación pertenece ahora a la carpeta donde se fijó, mientras que la vista y el orden siguen heredándose (#478)

### Correcciones

- Buscar texto que empieza por dígitos, como `1080p`, también encuentra nombres con una mayúscula después, como `1080P` (#1364)
- Un vídeo grabado en vertical muestra ahora en la vista previa el tamaño que se ve (1080 × 1920), no el tamaño horizontal en que está guardado
- Los botones de minimizar, maximizar y cerrar de Windows ya no se transparentan sobre los de Tetra cuando una herramienta extiende el marco dentro de la ventana
- Con «Expandir hasta la carpeta abierta» activado, el árbol de Este equipo se abre hasta la carpeta actual aunque sea un favorito, y el favorito sigue siendo la fila marcada (#1486)
- Las carpetas grandes se abren más rápido: sus archivos se leen en bloques más grandes y se listan mientras la ventana aún se está creando, así que una carpeta abierta desde otro programa, o al iniciar Tetra con ella, muestra sus archivos antes
- Los primeros menús contextuales tras una actualización, un reinicio o cerrar Tetra ya no tardan más en mostrar los elementos de otros programas: lo aprendido se conserva (#726)
- Las ventanas de la sesión anterior que vuelven detrás de otra se llenan con su contenido, sin franja vacía a la derecha ni abajo (#1756)
- Tras una actualización o un reinicio, las ventanas de la sesión anterior vuelven en su orden en la barra de tareas y apiladas como estaban, la última usada delante (#1730)
- Inicio, abierto en un lado de una pestaña dividida, ocupa solo ese lado, y la carpeta del otro lado sigue a la vista (#1031)
- Cerrar una división creada arrastrando una pestaña sobre otra devuelve ambas pestañas, cada una con su fijación y su nombre; una división creada con el botón sigue conservando solo el lado en uso (#1300)
- Las pestañas muestran el icono personalizado de una carpeta, como los favoritos de la barra lateral (#1176)
- Una carpeta anclada a Acceso rápido desde «Más opciones» aparece al instante en la barra lateral, sin reactivar la ventana (#1735)
- Una unidad que Windows no puede leer, como una memoria dañada o sin formatear, aparece junto a las demás unidades, y al abrirla se indica el motivo, con Reintentar y Formatear (#1516)
- Una actualización ya no restaura un acceso directo del escritorio o del menú Inicio que borraste o moviste (#1712)
- En el cuadro de cambio de nombre bajo un icono, que ajusta los nombres largos en varias líneas, Mayús+Arriba y Mayús+Abajo seleccionan por filas, e Inicio y Fin van al principio y al final de la fila (#1593)
- Los archivos arrastrados desde la lista remota de un programa FTP o SFTP se descargan en la carpeta donde los sueltas, en lugar de que el programa diga que no sabe dónde se soltaron (#699, #1373, #1615)
- Cuando las pestañas laterales se desplazan, el espacio vacío bajo ellas ya no quita sitio a la última pestaña (#1631)
- El informe de problema también oculta los nombres de una segunda ruta en la misma línea de registro (#1646)
- Se corrigió que un teléfono pudiera seguir sin aparecer en Este equipo después de desconectarlo y volver a conectarlo (#1713)
- Un archivo comprimido se abre ahora como lo que dice su contenido, así que un tar comprimido llamado `.tar` o un zip con la extensión equivocada ya no falla como dañado
- Cuando dos copias van a la vez y la posterior termina primero, su tarjeta de progreso ya no se queda en la esquina con «listo» y Cancelar; vuelve a la copia que sigue en marcha
- Un adjunto de correo u otro archivo arrastrado desde una página web en el navegador se guarda como ese archivo en lugar de como un enlace, y se muestra como una copia que puedes cancelar mientras el navegador lo descarga
- Un comando fijado de otro programa que resulta no aplicar a este elemento se queda en su sitio en el menú contextual, en gris, en vez de desaparecer y mover las filas de abajo (#1431)
- En la fila de iconos del menú contextual, las etiquetas bajo los iconos guardan distancia de los bordes y terminan en «…» en vez de tocarlos en idiomas con palabras largas
- Al comprimir archivos con el mismo nombre y distinta extensión, como `trip.docx` y `trip.pdf`, el zip lleva su nombre en vez del de su carpeta
- Copiar un archivo de 256 MB o más a una unidad redirigida por Escritorio remoto funciona en lugar de fallar con «El parámetro no es correcto» (#1804)
- Abrir \\tsclient en una sesión de Escritorio remoto enumera las unidades redirigidas desde tu propio equipo en lugar de fallar con «La dirección de red no es válida» (#1804)
- Una unidad desmontada por otro programa, como almacenamiento en la nube montado como disco o una imagen de disco expulsada, desaparece de Inicio, la barra lateral y sus pestañas abiertas en lugar de quedarse hasta reiniciar Tetra (#1782)
- Mantener pulsada la barra espaciadora ya no abre y cierra Vista rápida una y otra vez: solo lo hace la pulsación en sí (#1801)
- En una vista dividida, Ctrl+rueda y pellizcar sobre la parte de Vista rápida que queda sobre el otro lado ahora amplían la vista previa, no la lista de archivos del otro lado detrás (#1802)
- Las descripciones e indicaciones que nombran una tecla (Atrás, Adelante, Arriba, Actualizar, buscar, el cuadro de ruta, los botones de vista, el aviso de elementos ocultos de la barra de estado y más) muestran la tecla que diste al comando y la omiten si la borraste (#1778)
- En un Windows sin su componente PDF, la vista previa PDF lo dice en vez de afirmar que el archivo puede estar protegido o dañado, y las miniaturas PDF dejan de pedirlo (#1729)
- Una carpeta de Windows que tu cuenta no puede abrir ya no dice que el Explorador de archivos tampoco puede abrirla (#1718)
- Los archivos soltados sobre un acceso directo a una carpeta ahora se mueven o copian dentro de esa carpeta, como en el Explorador, en lugar de solo abrirla (#1786)
- La letra de unidad en «Agregar una ubicación de red» se elige en un desplegable en vez de en dos filas de botones
- La flecha de acceso directo se ve igual en cada elemento: en la miniatura de una imagen y en los enlaces simbólicos ahora también es la flecha azul de Windows, como en los accesos directos de al lado
- Una pestaña en una unidad o un recurso compartido de red muestra el icono de la unidad en vez de una carpeta, y también los lugares recientes de la barra de ruta y los menús Atrás y Adelante
- El panel de vista previa muestra junto al nombre de un acceso directo su propio icono, no un globo
- En Windows 10, elegir una aplicación para abrir un archivo ofrece «Usar siempre esta aplicación» (#1004), y «Cambiar…» en Propiedades enumera las aplicaciones en lugar de remitir a Configuración (#1019)
- Con «Abrir carpetas en Tetra» activado, «Abrir en ventana nueva» del Explorador abre al instante una ventana nueva de Tetra, sin una ventana del Explorador antes (#1528)
- En una ventana estrecha, los nombres y descripciones de Configuración siguen legibles en vez de partirse en cada letra; la lista o el botón de al lado se acorta (#1825)
- Agrupadas por nombre, las carpetas van ahora con los archivos a los grupos de sus letras; activa «Carpetas como grupo propio» para mantenerlas apartadas. Esa opción está en gris donde no hace diferencia (#1814)
- Una carpeta abierta desde el menú Inicio pasa al frente; Inicio ya no se queda abierto sobre Tetra (#1824)
- Un enlace simbólico a un archivo muestra el icono o la miniatura de su destino, con la flecha de acceso directo, en vez de una página en blanco (#1854)
- En Windows 11, «Cambiar…» en Propiedades vuelve a enumerar las aplicaciones en lugar de solo remitir a Configuración (#1865)
- La descripción y el resaltado de un botón ya no se quedan cuando el puntero salta directamente fuera de la ventana
- Un teléfono aparece con su propio nombre en la pestaña y la barra de ruta, y uno que no responde dice qué hacer
- Cuando una carpeta abierta desde Inicio no se puede abrir, Inicio se queda en lugar de dar paso a otra carpeta
- Los archivos copiados desde un teléfono o un servidor se vuelven a pegar, en lugar de fallar con «Interfaz no compatible»
- Una carpeta del teléfono con cientos de elementos se abre muchas veces más rápido
- Pegar miles de archivos cortados en Tetra ya no falla con «el portapapeles está en uso por otro programa», y otros programas ya no esperan por el portapapeles tras una copia o un corte así
- Cambiar una carpeta a Fotos o Iconos usa el tamaño predeterminado de Configuración › Exploración, salvo que la carpeta tenga un tamaño propio (#1737)
- En una pestaña dividida, Inicio en la barra lateral se abre en el lado en el que estás aunque el otro lado ya muestre Inicio (#1031)
- Borrar o mover una carpeta grande es más rápido: su tamaño ya no se calcula una y otra vez mientras se vacía
- En Windows 10, al extraer o listar un tar comprimido o un RAR podían faltar archivos sin aviso cuando el PC estaba ocupado
- Y vuelve a confirmar una eliminación permanente, un nuevo tamaño de icono predeterminado llega a las carpetas de imágenes, «Nuevo documento de texto» muestra su tecla y los textos que nombran una tecla muestran la que diste al comando. Un acceso directo que muestra la miniatura de su destino vuelve a llevar la flecha de acceso directo.
- Tetra ya no se cierra cuando un programa que lee la pantalla pregunta por una ventana que se acaba de cerrar, por ejemplo tras extraer archivos
- Mientras hay un diálogo abierto sobre un panel (nombres ya en uso, una confirmación), las teclas del panel como Ctrl+L, F5 o Ctrl+V ya no llegan al panel de detrás
- Cuando algunos de los elementos que eliminas no caben en la Papelera de reciclaje, Tetra ahora pregunta antes de mover nada, así que Cancelar los deja todos donde están
- Cuando un archivo no se puede leer en un zip, el mensaje ahora lo nombra en lugar de solo contar los omitidos

## 0.2.8 (2026-12-18)

### Correcciones

- Al añadir un favorito con Ctrl+D, Escritorio, Descargas, Documentos, Imágenes, Música y Vídeos ya no se añaden solos a la barra de favoritos

## 0.2.7 (2026-12-17)

### Correcciones

- Ctrl+D ahora añade la selección (o la carpeta mostrada) a favoritos, como en Chrome, en lugar de eliminar; Supr sigue moviendo a la papelera

## 0.2.6 (2026-12-17)

### Correcciones

- En el menú del engranaje, Tema, Color de énfasis, Posición de las pestañas y Posición de la barra de favoritos ahora se abren como submenús al dejar el puntero, en lugar de sustituir el menú al hacer clic
- Con la barra de favoritos a la derecha, la insignia de actualización ya no empuja el cuadro de búsqueda de Ajustes más allá del final de la fila de título, donde se cortaba su extremo

## 0.2.5 (2026-12-17)

### Correcciones

- Los botones de división (abrir un panel a la derecha / abajo) salieron de la barra de herramientas y ahora están fijos a la derecha del cuadro de búsqueda; ya no aparecen en el editor de la barra
- Las insignias de Git y SVN ahora aparecen en cada elemento: los nombres con caracteres no ASCII (como el japonés) y los elementos de SVN sin versionar no tenían la suya, y los repositorios grandes perdían sus insignias de sin cambios

## 0.2.4 (2026-12-17)

### Correcciones

- La búsqueda de pestañas (Ctrl+Mayús+A) ahora muestra todas las pestañas abiertas y cerradas recientemente; la lista se desplaza en lugar de detenerse en diez

## 0.2.3 (2026-12-17)

### Correcciones

- El programa antiguo que quedaba junto a Tetra tras una actualización (`tetra.exe.old`) ahora se elimina en cuanto nada se ejecuta desde él, en lugar de quedarse hasta el siguiente reinicio
- El botón «Agrupar por» de la barra de herramientas ya no está; la agrupación se ajusta en las opciones de ordenación, con el mismo criterio que la ordenación
- Las pestañas de la parte superior ahora se ajustan al nombre y los botones, entre un ancho mínimo y uno máximo

## 0.2.2 (2026-12-17)

### Funciones nuevas

- Ctrl+Mayús+A busca pestañas abiertas y cerradas recientemente: escriba para filtrar, Intro cambia a una abierta o reabre una cerrada. Meter en la cesta de archivos ya no tiene atajo predeterminado. Un botón de búsqueda de pestañas está delante de las pestañas en ambas disposiciones
- El estado de las copias de trabajo de Git y SVN ahora se muestra como insignia tras el nombre, como en OneDrive: marca verde sin cambios, marca roja modificado, más azul añadido y signo de interrogación gris sin seguimiento. Una carpeta muestra el peor estado de su interior. Lo lee el propio comando git/svn, en segundo plano y solo en carpetas locales

### Correcciones

- La fuente de la interfaz vuelve a ser Pretendard JP, incluida en la aplicación: una fuente guardada con ese nombre ya no se sustituye por la del sistema en un equipo sin el archivo de fuente, y Configuración muestra el valor predeterminado como «Predeterminada (Pretendard JP)»
- La fila integrada de la barra es ahora Nueva carpeta, Nuevo archivo, Copiar, Pegar, Cortar, Cambiar nombre, Eliminar, Copiar ruta, Abrir terminal, Ordenar, Vista, Árbol de carpetas, Vista previa y los botones de dividir. La paleta del editor también ofrece Abrir la cesta de archivos, Vigilancia de carpetas y Agrupar; Nuevo archivo de texto desaparece de la barra. Una pestaña vertical bloqueada mantiene el mismo tamaño, y añadir o quitar del Acceso rápido se vuelve a leer tras aplicarlo Windows
- La marca de Tetra en la esquina superior izquierda es un poco más pequeña y ahora lleva el nombre Tetra al lado, y la columna vertical de pestañas ya no tiene un botón que la reduzca a iconos. Un plegado guardado se ignora, así que la columna sigue abierta con los nombres

## 0.2.1 (2026-12-16)

### Correcciones

- Se incorporaron las correcciones de Arke v0.13.1 y v0.13.2: muchas correcciones de pérdida de datos, bloqueos y menús, varias carpetas se abren en pestañas o ventanas desde su menú, y los lectores de pantalla leen las filas de forma más completa. Con la barra de favoritos a la derecha, la insignia de actualización aparece a la izquierda del buscador en lugar de desplazar los botones de la ventana
- Inicio ahora también muestra las secciones Acceso rápido y Este equipo, como la barra de favoritos
- Una pestaña bloqueada ahora solo se mantiene abierta: ya no conserva su carpeta, así que subir a la carpeta principal, atrás y adelante y cualquier otra navegación ocurren en el sitio en vez de abrir una pestaña nueva
- Las carpetas fijadas al Acceso rápido del Explorador ya no se copian a tus favoritos, donde aparecían dos veces junto a la sección Acceso rápido; las copias ya existentes se eliminan, y los grupos y los favoritos que añadiste tú se quedan

## 0.2.0 (2026-12-15)

### Funciones nuevas

- Tetra ahora incluye Arke 0.13.0: los tipos de archivo comunes tienen iconos propios, una vista de lista (Ctrl+Mayús+5) hace caber cientos de archivos en pocas pantallas, cada carpeta recuerda su vista, ordenación, agrupación y columnas, las copias en red son mucho más rápidas y cualquier copia puede pausarse, una unidad BitLocker bloqueada ofrece Desbloquear, una carpeta sin permiso ofrece «Obtener acceso permanentemente…», las redirecciones de WebDAV a otro servidor preguntan primero y nunca envían sus credenciales, y la interfaz también está en tailandés. Las funciones propias de Tetra (cuatro paneles, ubicación de la barra de favoritos, fila de título de ancho completo, editor de la barra de herramientas, cesta de archivos, cambio de nombre por lotes y etiquetas) no cambian.
- La barra de favoritos tiene un grupo Red para unidades asignadas, recursos compartidos y ubicaciones remotas guardadas. Este equipo muestra la carpeta del usuario, el almacenamiento en la nube, las unidades locales, WSL, los teléfonos y la Papelera de reciclaje. El menú de un grupo puede llegar a ser el doble de alto.
- Ctrl+Alt+G, mientras un cuadro de diálogo Abrir o Guardar de otra aplicación está en primer plano, enumera las carpetas abiertas en Tetra. Elige una y ese cuadro de diálogo la abrirá. El atajo solo se registra en ese caso, por lo que queda libre en el resto de situaciones. Desactívalo en Configuración › General o cambia la tecla en Métodos abreviados de teclado.
- Un programa, acceso directo o archivo de icono en la barra de favoritos y en Administrar favoritos muestra su propio icono de Windows.
- Al pasar el cursor sobre una carpeta o archivo favorito, ahora se muestra su ruta absoluta en una información sobre herramientas debajo, y hacer clic derecho en una fila del administrador de favoritos abre el mismo menú que su botón ….
- La barra de favoritos distingue entre grupos, carpetas y archivos: los grupos muestran un icono de una pila de tarjetas con la flecha del menú desplegable, las carpetas muestran el mismo icono de carpeta amarilla que la lista de archivos y los archivos muestran el mismo icono que en la lista de archivos; el menú desplegable de los grupos usa los mismos iconos.
- Nuevo grupo y Cambiar nombre en la barra de favoritos ahora abren Administrar favoritos con el campo de nombre listo para escribir, en lugar del campo de entrada defectuoso de la propia barra. Lo que se llamaba "Marcadores" ahora se llama "Favoritos" en toda la aplicación, para coincidir con el Explorador de Windows; la barra de favoritos conserva su lugar y sus grupos guardados.
- Un botón de estrella al principio de la barra de favoritos abre Administrar favoritos.
- Los favoritos ahora son una sola lista: añadir una carpeta desde una pestaña, el panel de carpetas, Propiedades o la ventana de favoritos la pone en el mismo sitio, y tus favoritos de Inicio existentes se fusionan sin duplicados. Inicio muestra los favoritos en secciones — primero los sin grupo y luego cada grupo bajo su nombre — y un grupo cerrado en la barra de favoritos también está cerrado en Inicio.
- Se puede mostrar una columna con el árbol de carpetas junto a los paneles (Ctrl+Shift+E o Configuración › Barra lateral e Inicio). Como el panel de navegación del Explorador de archivos, sigue la carpeta del panel activo, expande las carpetas hasta llegar a ella y abre una carpeta en el panel activo al hacer clic en ella. Arrastra el borde para cambiar el tamaño y haz doble clic en él para usar el ancho predeterminado.
- Ctrl+Alt+N crea un archivo de texto nuevo en la carpeta que estás viendo y comienza a cambiarle el nombre, con el nombre seleccionado y la extensión sin cambios. El mismo comando está en el menú Nuevo de la carpeta y en Métodos abreviados de teclado, donde se pueden cambiar las teclas.
- Al reiniciar, se abre la última sesión: pestañas, diseño de los paneles, pestaña y panel seleccionados, color y bloqueo de las pestañas, y vista de cada panel. Si una carpeta ya no existe, se abre la carpeta más cercana por encima de ella o Inicio. Un archivo de configuración antiguo que todavía indica Inicio, la opción predeterminada anterior, se cambia a la última sesión una sola vez. El valor predeterminado es una sola ventana: Ctrl+N, Abrir en una ventana nueva y las carpetas procedentes de otras aplicaciones se abren como pestañas, y varias ventanas guardadas se restauran como una sola. Activa Permitir varias ventanas en Configuración para que cada una tenga su propia ventana.
- Al iniciar por primera vez se crean cinco etiquetas predeterminadas (Importante, Trabajo, Personal, Hecho, Archivo), también en un perfil existente sin etiquetas; al borrarlas no vuelven. El cuadro de búsqueda encuentra archivos etiquetados con `tag:name`, y el clic derecho en el logotipo de Tetra en la fila del título ya no muestra un menú vacío.
- Se puede eliminar una etiqueta desde el menú de etiquetas, lo que la quita de todos los archivos. El cuadro de búsqueda acepta `tag:name` y la columna Etiquetas se puede ordenar.
- En el panel de búsqueda se pueden elegir etiquetas como fichas para encontrar archivos que tengan todas (lo mismo que escribir `tag:name`). En Ajustes › General › Datos de configuración, las etiquetas se pueden restablecer a las cinco predeterminadas: un archivo conserva una etiqueta predeterminada que ya tenga y las demás se eliminan.
- El editor de la barra ahora muestra la fila como la barra de título — iconos en una línea — sobre una cuadrícula de los botones que pueden unirse. Arrastre un icono a la barra para agregarlo, a lo largo de la barra para moverlo (un marcador muestra el hueco donde caerá) y fuera de la barra para quitarlo; no hay botones × ni +. Los cambios se aplican al pulsar Listo y Escape los descarta. «Usar el conjunto predeterminado» pregunta antes.
- Novedades, el instalador y la descripción del servicio de búsqueda ahora están disponibles en los diez idiomas de la interfaz de usuario: las notas de la versión se han traducido al japonés y al coreano (los demás idiomas mantienen los elementos en inglés bajo sus propios encabezados hasta que se traduzcan), el programa de instalación ofrece japonés, coreano, alemán, español, francés, portugués de Brasil y ruso, y la descripción del servicio Tetra Index está escrita en el idioma que Tetra estaba usando cuando se instaló el servicio

### Correcciones

- El encabezado de las pestañas verticales muestra el logotipo de Tetra en lugar del texto Pestañas, y sus botones de áreas de trabajo y de pestañas en la parte superior se han trasladado a los menús y a la franja superior. Un nuevo conmutador en el encabezado contrae la columna de pestañas verticales en una barra estrecha de iconos de pestañas (con la pestaña activa, las pestañas ancladas y la información sobre herramientas) y la vuelve a expandir; se recuerda la elección. La columna de pestañas también conserva el ancho definido al arrastrarla.
- El título de la ventana ahora termina en "- Tetra". El botón Nuevo archivo de la barra de título usa un icono de archivo vacío en lugar de un signo más. De forma predeterminada, la columna Tipo está oculta y las extensiones de nombre de archivo están visibles; los archivos de configuración existentes reciben esos nuevos valores predeterminados una sola vez y después conservan tus elecciones. La pestaña vertical seleccionada ya no tiene una barra de color a la izquierda, y la barra de marcadores no tiene borde inferior.
- Las vistas previas de PDF ya no pueden hacer que Tetra se cierre de forma inesperada al salir
- Al pasar el puntero por la barra de direcciones, se muestra la ruta completa debajo. El número de paneles de una pestaña dividida es una discreta etiqueta gris, y una pestaña de color se oscurece con texto blanco al seleccionarla. Las etiquetas nuevas eligen un color de una fila de muestras y muestran la etiqueta en la que se convertirán. Las fechas usan yyyy/MM/dd HH:mm de forma predeterminada. La barra espaciadora abre Quick Look, y Personalizar la barra de herramientas está en el menú de la barra de título.
- La sección Novedades ya está disponible en los diez idiomas: los registros de cambios en alemán, español, francés, portugués de Brasil y ruso están totalmente traducidos, en lugar de recurrir al inglés, y todos los cambios futuros deberán traducirse a los otros nueve idiomas antes de cada publicación. La fecha de captura de una foto, tanto en la vista previa como en Propiedades, sigue el orden de fecha del idioma de la interfaz, y los porcentajes (zoom, escala de la interfaz, opacidad del fondo) incluyen el espacio francés antes de %
- Tetra ahora incluye Arke 0.12.3: las contraseñas guardadas se limitan a cada ubicación (esquema, usuario, host y puerto) y las contraseñas existentes asociadas solo al host se adoptan; las redirecciones de WebDAV ya no filtran credenciales; la extracción de archivos comprimidos se detiene antes de que se llene la unidad; las actualizaciones vuelven a verificar su firma antes de instalarse; una instancia de Tetra que se ejecuta como administrador junto a un escritorio normal muestra un escudo en la fila del título, y el instalador vuelve a iniciar Tetra a través del shell del escritorio. Las funciones propias de Tetra (cuatro paneles, barra de marcadores, editor de la barra de herramientas, cesta de archivos y cambio de nombre por lotes) no cambian.
- Correcciones al renombrar en lote: el interruptor «Añadir números» vuelve a funcionar con el patrón predeterminado `{name}`. Los nombres que ya llevan el número correcto se quedan como están en vez de renumerarse. `{name}.{ext}` ya no añade un punto final a carpetas ni a archivos sin extensión, y un archivo sin cambios ya no se marca como duplicado cuando otro intenta quedarse con su nombre.
- La ventana de cambiar nombres se rediseña en torno a tarjetas por pasos (patrón de nombre con tokens pulsables y preajustes, buscar y reemplazar, numeración, opciones) y una tabla de vista previa que resalta lo que cambió y muestra el estado de cada fila con una insignia; «Aplicar las filas sin problema» solo aparece cuando hay un problema.
- En Administrar favoritos, hacer clic en un espacio vacío ahora cierra el menú contextual de la fila, como en los demás menús. Los menús de desbordamiento y de color de pestaña de la barra de título se cierran de la misma manera.
- La barra de favoritos ahora puede colocarse, además de arriba, como una columna de árbol vertical a la izquierda (junto a las pestañas verticales) o a la derecha (en el borde de la ventana). Elige su posición en Configuración › Barra lateral e inicio; la columna se puede redimensionar y recuerda los grupos expandidos o contraídos.
- La barra de título ahora abarca todo el ancho de la ventana, sobre las columnas laterales: con el árbol de favoritos a la izquierda, el logotipo de Tetra queda sobre él; a la derecha, quedan sobre él el engranaje de Configuración y los botones de ventana. Las pestañas verticales empiezan justo debajo de la barra de título, alineadas con la parte superior del contenido.
- La columna de árbol de favoritos a la derecha ya no muestra una línea en su borde hacia los paneles. El borde tiene el color de fondo de la propia columna en reposo y solo se ilumina bajo el puntero o al arrastrarlo para cambiar el ancho. A la izquierda se mantiene la línea fina clara.
- La columna del árbol de favoritos ya no se puede estrechar por debajo de 148px, el ancho exacto del engranaje de Configuración y los botones de ventana sobre un árbol a la derecha.
- La columna de árbol de favoritos a la izquierda o a la derecha ahora es más estrecha por defecto (180 px en lugar de 220). El ancho que hayas ajustado tú se conserva.
- En el tema claro, el fondo del panel de carpetas ahora es un blanco más brillante con el material Mica, casi tan brillante como con el material Sólido, en lugar del tono más grisáceo que se transparentaba.
- Alt+Z ya no ejecuta programas desde el Portapapeles: un programa, script o acceso directo copiado abre su carpeta con el archivo seleccionado en lugar de ejecutarlo. La API de integración ahora solo ejecuta los comandos de navegación y visualización incluidos en una lista de permitidos; se rechazan los terminales (incluido el terminal de administrador), la apertura de la selección, los comandos del Portapapeles, el cambio de nombre y el cierre de pestañas o paneles.
- En el tema oscuro, una pestaña de color no seleccionada ahora muestra su color con más claridad, y la pestaña actual sin color se distingue mejor, con un borde más brillante y un fondo ligeramente más claro.
- Las compilaciones de depuración pueden abrir el editor de la barra de herramientas al iniciar con `ARKE_DEBUG_OPEN=toolbar-editor`, para que las capturas y las comprobaciones manuales lleguen a él sin usar la GUI. Las compilaciones de lanzamiento ignoran la variable.
- La Papelera de reciclaje del menú Este equipo de la barra de favoritos ahora ofrece «Vaciar la Papelera de reciclaje» en su menú contextual, preguntando antes como la página de la Papelera.
- La limpieza de Excel ya no sobrescribe un libro que cambió en el disco mientras se limpiaba, nunca sobrescribe una copia de seguridad existente (en su lugar, usa copias numeradas) y no vuelve a crear una carpeta eliminada. El salto a cuadros de diálogo ahora comprueba que el cuadro de diálogo de archivo sigue en primer plano y que el foco está en el cuadro del nombre de archivo antes de escribir la ruta y antes de pulsar Entrar, de modo que una ruta no pueda acabar en otro programa.
- Las confirmaciones de eliminación permanente ahora empiezan en Cancelar, así que un Intro o Espacio accidental después de Mayús+Supr no elimina nada; para eliminar hay que ir al botón o pulsar Y. El cambio con Espacio del programa de vista previa externo ahora se comparte entre todos los paneles y pestañas en lugar de desincronizarse, en un libro se muestra la hoja elegida en último lugar aunque una anterior termine de cargar después, y la vista previa de una carpeta con muchísimos elementos ya no los reúne ni ordena todos.
- Ctrl+Alt+D ahora abre una pequeña ventana emergente de favoritos, como la estrella de marcadores de Chrome: asigna un nombre al favorito,
  elige el grupo al que irá (o el nivel superior) o crea un grupo nuevo al momento. Cuando la carpeta
  o el archivo ya es un favorito, la ventana emergente muestra su grupo y permite moverlo o quitarlo. Ctrl+D
  sigue eliminando y Ctrl+Shift+D sigue comparando carpetas.
- El cuadro de búsqueda de la fila del título permanece contraído a la mitad de su ancho anterior y se expande hasta el mismo tamaño de siempre. Agregar a favoritos coloca el archivo o la carpeta en la barra de favoritos. El menú de esa barra solo muestra los comandos que se pueden ejecutar, y el primer grupo nuevo ya no copia Acceso rápido en un grupo de favoritos anteriores.
- La sección Introducción del primer inicio ya no incorpora los elementos anclados de Acceso rápido de Windows a los favoritos de forma predeterminada: siguen apareciendo en la lista, sin marcar, y el grupo integrado Acceso rápido de la barra de favoritos los muestra. Los favoritos antiguos se copian en la barra de favoritos como un único grupo "Favoritos anteriores", en lugar de como vínculos sueltos.
- Un perfil nuevo empieza con pestañas verticales y la barra de favoritos arriba, se elija el preajuste que se elija en la página de bienvenida. Esa página ahora pregunta directamente, en su primera pantalla, si Tetra debe abrir las carpetas en lugar del Explorador de archivos; no se registra nada hasta elegirlo allí.
- Este equipo y Red en la barra de favoritos no se pueden editar. Muestran el equipo, y cualquier unidad, carpeta en la nube, teléfono o recurso compartido nuevo aparece automáticamente.
- El árbol de carpetas ahora muestra las carpetas de un servidor de archivos: las unidades de red, los recursos compartidos abiertos recientemente y las ubicaciones remotas guardadas son raíces en la columna del árbol, y el árbol se abre hasta la carpeta actual igual que en un disco local. El árbol de la barra lateral también sigue las carpetas de red en Red.
- El editor de la barra de herramientas ahora ofrece el botón «Mostrar árbol de carpetas»: al añadirlo a la fila de la barra de título muestra u oculta la columna del árbol, el mismo interruptor que Ctrl+Mayús+E, encendido mientras el árbol se ve.
- El menú del engranaje de Configuración ahora incluye un interruptor "Mostrar árbol de carpetas", junto a los demás interruptores para mostrar u ocultar elementos, con el atajo Ctrl+Shift+E visible en la fila.
- Tetra comprueba si hay una versión más reciente en GitHub y se sustituye cuando coincide el SHA-256 publicado. Las compilaciones de versiones preliminares pasan a la siguiente versión preliminar.
- Los detalles de los errores de la limpieza de Excel, las comprobaciones de actualizaciones y la desinstalación de Tetra ahora siguen el idioma de visualización, en lugar de mostrarse siempre en inglés
- Las fechas, los números y las celdas de las hojas de cálculo ahora siguen el idioma de la interfaz: las fechas completas usan su orden (15.03.2024 en alemán), los recuentos y los tamaños de archivo, sus separadores (1.234.567 y 1,5 KB), y las vistas previas de los libros representan los porcentajes, las fechas y VERDADERO/FALSO como lo hace Excel en ese idioma. La búsqueda de Configuración también encuentra filas mediante sinónimos en todos los idiomas, y `dm:heute` / `dm:aujourd'hui` funcionan como palabras clave de fecha.
- Los mensajes de error de ubicaciones remotas (SFTP/WebDAV/teléfono) y de archivos comprimidos ya están totalmente traducidos: el motivo que incluyen ya no se queda en inglés, y algunos mensajes que todavía decían Arke ahora dicen Tetra.
- El índice de búsqueda de todo el equipo se almacena junto a la configuración, en `%APPDATA%\Tetra`. Si queda un índice en la carpeta local, se mueve allí en el siguiente inicio.
- Fiabilidad del índice de búsqueda: cuando llegan demasiados cambios a la vez o no se puede enumerar una carpeta por completo, Tetra ahora recuerda entre reinicios que es necesario reconstruirlo, en lugar de permitir que el punto de control se salte los cambios que faltan; además, un listado parcial de una carpeta ya no marca como eliminados los archivos que no llegó a ver.
- El instalador ya no ejecuta el Tetra que ya está en el PC con derechos de administrador: le pide que se cierre como el usuario que inició Setup, y una instalación para todos los usuarios fuera de Program Files se desinstala sin ejecutar el exe existente, de modo que un exe reemplazado no puede obtener derechos de administrador desde Setup o el desinstalador.
- «Seguir en ejecución al cerrar las ventanas» ahora está desactivado de forma predeterminada en los perfiles nuevos; Tetra se abre lo bastante rápido sin quedarse en segundo plano. Los ajustes existentes no cambian y el interruptor sigue en Ajustes y en la página de primer inicio.
- El selector de idioma (en la página de bienvenida y en Configuración) ahora coloca el inglés, el japonés, el coreano y el chino al principio, después del idioma del sistema.
- El editor de diseño ya no organiza Inicio, favoritos, Este equipo ni Red. Estos elementos permanecen en la barra de favoritos. Con las pestañas en la parte superior, abrir el editor no restaura la antigua columna izquierda.
- El botón de lápiz "Editar diseño" de la fila de navegación de cada panel está oculto de forma predeterminada; el editor de diseño se sigue abriendo desde el menú de la barra del panel ("Editar diseño…"). Los archivos de configuración existentes ocultan el lápiz una vez y después conservan tu elección. Con las pestañas en la parte superior, la antigua barra lateral izquierda (Inicio, favoritos, Este equipo, Red) ya no se muestra, por lo que los paneles de archivos ocupan todo el ancho; las pestañas verticales no cambian.
- Arrastrar el logotipo de Tetra en la fila del título, el encabezado de una pestaña o la barra lateral mueve la ventana.
- "Abrir carpetas en Tetra" ya no registra Tetra en todo el equipo desde una instalación por usuario, ni solicita nunca aprobación de administrador para hacerlo: ese registro habría hecho que todas las cuentas apuntaran a un archivo exe que un usuario puede sustituir. Los programas ejecutados como administrador siguen abriendo el Explorador de archivos con una instalación por usuario (Configuración lo indica, y una instalación para todos los usuarios lo cambia); el registro para todos los usuarios ahora también especifica quién puede iniciar y llamar a la clase COM de Tetra, en lugar de dejarlo en manos de los valores predeterminados del equipo
- «Abrir carpetas en Tetra» ahora se registra como Maguro: Tetra añade su propio verbo a las carpetas y unidades de su cuenta y lo convierte en el predeterminado, en lugar de sobrescribir los verbos de carpeta del shell y delegar en una clase COM. Un registro anterior se migra automáticamente, restaurando primero lo que había antes. Tetra tampoco inicia ya un proceso de comprobación, y las carpetas virtuales como el Panel de control y Este equipo siguen en el Explorador de archivos. Win+E sigue funcionando como antes, y el registro para programas que se ejecutan como administrador sigue haciéndose solo con el botón «Corregir».
- Una pestaña nueva (Ctrl+T o el botón +) ahora abre Inicio, con favoritos, unidades y archivos recientes para elegir, en lugar del cuadro «Ir a la carpeta». El cuadro y una pestaña en la carpeta actual siguen disponibles en Ajustes › Pestañas y barra lateral.
- Cerrar un panel es más fácil: ahora hay una × fija en el extremo derecho de la barra de direcciones de cada panel de carpeta. Con varios paneles cierra ese panel; cuando es el único panel de la pestaña, cierra la pestaña (una pestaña bloqueada permanece, como con Ctrl+W). «Cerrar panel» desapareció del editor de la barra de herramientas, ya que el botón no necesita colocarse.
- Escritorio, Descargas, Documentos, Imágenes, Música y Vídeos de Este equipo en los favoritos ahora se pueden ocultar con Ocultar en su menú contextual. Una carpeta oculta sigue en Administrar favoritos, atenuada, donde Mostrar de nuevo en su menú contextual la devuelve.
- Este equipo en los favoritos ahora muestra de forma predeterminada Escritorio, Descargas, Documentos, Imágenes, Música y Vídeos junto a tu carpeta de usuario, con sus propios iconos.
- «Abrir carpetas en Tetra» ahora se registra solo para su cuenta. Activar o desactivar la opción nunca pide aprobación de administrador ni escribe para todo el equipo; el registro para programas que se ejecutan como administrador solo se hace con el botón «Corregir» de la configuración. Cuando el registro ya existe, Tetra ya no reescribe su clase COM ni inicia un proceso de comprobación en cada arranque, por lo que la protección de punto de conexión, como Microsoft Defender, ve mucha menos actividad de registro y de procesos.
- La canalización de Tetra en segundo plano ahora solo acepta al mismo usuario de Windows, y Tetra comprueba que la canalización pertenece realmente a Tetra antes de enviarle una carpeta o una solicitud de API. Si la copia de seguridad guardada del controlador de carpetas anterior está dañada, Tetra ahora se detiene y muestra un error, en lugar de considerarla silenciosamente como inexistente y perder el registro del controlador anterior.
- Endurecimiento tras una revisión de la plataforma: un volumen NTFS manipulado o dañado ya no puede agotar la memoria del servicio de índice, y una conexión que falla ya no lo bloquea. El registro o la restauración del controlador de carpetas se serializa entre los procesos de Tetra, y solo los nombres de archivo de las versiones de Tetra cuentan como registro de Tetra. Una carpeta cuya apertura Tetra no responde a tiempo vuelve al Explorador de archivos en lugar de perderse. La instalación o eliminación del servicio en segundo plano se rechaza mientras haya una DLL junto a Tetra, que no incluye ninguna.
- Un archivo de Markdown u Office manipulado ya no puede hacer que la vista previa deje de responder o se cierre: las citas
  y las listas con anidamiento profundo se aplanan al superar un límite de profundidad, y las tablas de los documentos mantienen un número limitado de columnas y de niveles de anidamiento. Pegar un contenido enorme del Portapapeles en un campo de texto ahora se detiene al alcanzar un límite de longitud, en lugar de
  bloquear la ventana, y los controles deslizantes del tamaño de los iconos y de la opacidad del fondo notifican su valor numérico
  a los lectores de pantalla, que también pueden ajustarlos directamente.
- Refuerzo de remoto y vista previa: un listado WebDAV que llega gota a gota ahora agota el tiempo de espera en lugar de retener su hilo; renombrar un archivo por SFTP ya no puede reemplazar un archivo creado entretanto (donde el servidor lo admite); un teléfono que deja de responder ya no acumula solicitudes obsoletas detrás de él; y los documentos de Office y libros EPUB con un directorio interno desmesurado se rechazan antes de leerse.
- Escribir una dirección en un panel de una pestaña dividida desplaza ese panel, incluso si la pestaña está bloqueada. El espacio vacío bajo las pestañas cierra todas las pestañas desbloqueadas y ya no ofrece expandir el árbol de carpetas. Se puede asignar un nombre a cualquier pestaña, y este se conserva al cambiar de carpeta.
- Las flechas de división de la barra de título (duplicar pestaña a la derecha y hacia abajo) ahora adoptan tu color de énfasis, atenuado en reposo y pleno bajo el puntero, para que los controles de los paneles destaquen sobre el resto de la barra de herramientas. Al cambiar el color principal en Configuración, estas flechas también cambian.
- En el tema oscuro, las flechas de los botones de división ahora son casi negras sobre el color principal brillante, en lugar de blancas. El tema claro mantiene las flechas blancas.
- Los botones de división (añadir un panel a la derecha o abajo) ahora están rellenos con el color principal y tienen una flecha blanca, para destacar en la barra de título. Se oscurecen un poco al pasar el cursor y se mantienen grises al alcanzar el límite de paneles.
- El fondo relleno de los botones de división ahora está retraído, por lo que ya no parecen más grandes que los demás botones de la barra de herramientas. El área de clic y el espaciado se mantienen.
- En una pestaña de color seleccionada, el distintivo con el número de paneles, el botón de bloqueo y el botón de cierre ahora
  adoptan el mismo color blanco de primer plano que el nombre de la pestaña, para que sigan siendo visibles sobre el fondo oscuro.
- Al seleccionar varias etiquetas en la búsqueda ahora se muestran los archivos que tienen cualquiera de ellas, en lugar de solo los que tienen todas. Lo mismo se aplica a varios términos `tag:` escritos en el cuadro de búsqueda.
- La marca ahora es Tetra en todas partes: las imágenes destacadas de Arke ya no están en Novedades, la interfaz en tailandés dice Tetra, y el ID de aplicación de Linux, la entrada de escritorio, la acción de polkit, el servicio de índice, los paquetes e `install.sh` son de Tetra (no se promete ningún repositorio de paquetes, porque Tetra no tiene). El informe de problemas ya no ofrece la dirección de soporte de Arke, y la documentación y el instalador llevan el nombre Tetra. La atribución a Arke se mantiene.
- La descarga de la versión ahora es simplemente `Tetra.exe` (con `Tetra.exe.sha256` y `Tetra.exe.minisig`), y las notas de la versión firmadas son `notes.md`, sin versión ni arquitectura en los nombres de archivo. La versión está en la etiqueta de la versión y en la firma que comprueba el actualizador.
- Tetra tiene un logotipo nuevo: un pliegue de tetraedro verde azulado sustituye a la cuadrícula de cuatro paneles en la ventana, en la barra de tareas y en el instalador.
- Arrastrar el logotipo de Tetra en la barra de título vuelve a mover la ventana, en cualquier posición de favoritos. Con la barra de favoritos arriba o a la derecha no se podía arrastrar toda la zona del logotipo, y a la izquierda no se podía arrastrar la imagen del logotipo.
- Se corrigió un cierre inesperado en el editor de la barra de herramientas: arrastrar un botón al espacio vacío tras la última tarjeta ahora lo mueve al final en lugar de cerrar la aplicación.
- En el editor de la barra de herramientas, al pasar el cursor sobre un botón de la banda o una tarjeta de la paleta, ahora se muestra su nombre completo en una información sobre herramientas debajo.
- «Abrir en terminal (administrador)» ahora muestra el escudo UAC azul y dorado completo en todas partes donde aparece su icono: el editor de la barra de herramientas, la barra de título y los menús. Antes solo se dibujaba el cuarto azul del escudo, que parecía un rayo.
- El icono de escudo del terminal de administrador ahora se dibuja en un solo color como los demás iconos de comandos, en lugar de destacar en azul y dorado.
- Cerrar una pestaña durante una copia, un movimiento o una eliminación ya no hace perder Deshacer: la operación finalizada se registra aunque su panel ya no exista, y un trabajo cuyo resultado no llega nunca se muestra como desconocido en lugar de completado. Si se cancela o falla una operación de Deshacer o Rehacer a medias, los elementos restantes se conservan y se pueden deshacer, en lugar de descartarse.
- Todos los botones de la barra de herramientas se pueden mover o quitar. El color de énfasis de Tetra es el verde azulado, y la interfaz usa la fuente Pretendard JP incluida. El engranaje de Configuración abre primero un menú breve; Configuración… abre la página. Las áreas de trabajo guardadas se han eliminado. Los grupos anidados en el administrador de favoritos se mantienen en una sola columna. Alt+Z se registra de nuevo después de que otro programa libere la tecla.
- Una versión publicada sin firma de actualización ya no se ofrece como actualización, en lugar de descargarse y después rechazarse.
- Las comprobaciones automáticas de actualizaciones ahora se ejecutan como máximo una vez al día —al arrancar Tetra o mientras sigue en ejecución, lo que ocurra primero una vez transcurrido un día—, en lugar de aproximadamente una vez por hora. La comprobación manual funciona como antes, en cualquier momento.
- Las actualizaciones ahora se verifican con la propia clave de firma de Tetra: una actualización descargada solo se instala con una firma minisign válida de la clave integrada en Tetra, y esta se vuelve a comprobar antes de instalarla, independientemente del tiempo que haya esperado. Las descargas directas deben proceder de GitHub, y la descarga de una actualización se detiene al alcanzar el tamaño indicado por GitHub (512 MiB como máximo). El README y las notas de cambios del sistema ahora describen con precisión la comprobación de actualizaciones cada hora; esta puede desactivarse en Configuración.
- En la pregunta sobre abrir carpetas de la página de bienvenida, «Abrir carpetas en Tetra» ahora lleva una insignia de «Recomendado», para que la opción sugerida se distinga fácilmente. No se registra nada hasta elegirla; seguir con el Explorador de archivos sigue siendo la opción marcada.

## 0.1.4 (2026-12-14)

### Funciones nuevas

- Las etiquetas se pueden elegir como chips en el panel de búsqueda para encontrar archivos que las tengan todas (igual que escribir `tag:nombre`). En Configuración › General › Datos de configuración se pueden restablecer las etiquetas a las cinco predeterminadas; una etiqueta predeterminada que un archivo ya tenga se conserva y las demás se eliminan.
- Cerrar un panel es más fácil: hay una × fija en el extremo derecho de la barra de direcciones de cada panel de carpeta. Con varios paneles cierra ese panel; si es el único del tab, cierra el tab. «Cerrar panel» desapareció del editor de la barra de herramientas.
- La Papelera de reciclaje del menú Este equipo de la barra de favoritos ahora ofrece «Vaciar la Papelera de reciclaje» en su menú contextual, pidiendo confirmación antes.

### Correcciones

- Se crean cinco etiquetas iniciales (Importante, Trabajo, Personal, Hecho, Archivo) la primera vez, también en un perfil existente sin etiquetas; si se borran no vuelven. El cuadro de búsqueda encuentra archivos etiquetados con `tag:nombre`, y hacer clic derecho en la marca de Tetra en la fila del título ya no muestra un menú vacío.
- Arrastrar un botón de la barra de herramientas al extremo vacío ya no provoca un cierre inesperado.

## 0.1.3 (2026-12-14)

### Correcciones

- «Abrir carpetas en Tetra» ahora se registra como Maguro: Tetra añade su propio verbo a las carpetas y unidades de su cuenta y lo convierte en el predeterminado, en lugar de sobrescribir los verbos de carpeta del shell y delegar en una clase COM. Un registro anterior se migra automáticamente, restaurando primero lo que había antes. Tetra tampoco inicia ya un proceso de comprobación, y las carpetas virtuales como el Panel de control y Este equipo siguen en el Explorador de archivos. Win+E sigue funcionando como antes, y el registro para programas que se ejecutan como administrador sigue haciéndose solo con el botón «Corregir».
- «Abrir carpetas en Tetra» ahora se registra solo para su cuenta. Activar o desactivar la opción nunca pide aprobación de administrador ni escribe para todo el equipo; el registro para programas que se ejecutan como administrador solo se hace con el botón «Corregir» de la configuración. Cuando el registro ya existe, Tetra ya no reescribe su clase COM ni inicia un proceso de comprobación en cada arranque, por lo que la protección de punto de conexión, como Microsoft Defender, ve mucha menos actividad de registro y de procesos.
- El árbol de carpetas ahora muestra las carpetas de un servidor de archivos: las unidades de red, los recursos compartidos abiertos recientemente y las ubicaciones remotas guardadas son raíces en la columna del árbol, y el árbol se abre hasta la carpeta actual igual que en un disco local. El árbol de la barra lateral también sigue las carpetas de red en Red.

## 0.1.2 (2026-12-14)

### Correcciones

- Novedades ahora está disponible en los diez idiomas: los registros de cambios en alemán, español, francés, portugués de Brasil y ruso están completamente traducidos en lugar de recurrir al inglés, y cada cambio futuro debe traducirse a los otros nueve idiomas antes de lanzar una versión
- La fecha de toma de una foto en la vista previa y en Propiedades sigue el orden de fecha del idioma de la interfaz, en lugar de mostrar siempre el año primero
- Los porcentajes —zoom, escala de la interfaz y opacidad del fondo— incluyen el espacio francés antes de %

## 0.1.1 (2026-12-13)

### Correcciones

- La descarga de la versión ahora se llama simplemente `Tetra.exe` (y `notes.md` para las notas), sin versión ni arquitectura en el nombre. La actualización automática busca estos nombres fijos desde esta versión.
- Los detalles de error están traducidos en los diez idiomas: limpieza de Excel, extracción de archivos, errores remotos (SFTP/WebDAV) y mensajes de actualización/eliminación ya no mezclan inglés en otros idiomas.
- What's new, el instalador y la descripción del servicio de índice ahora hablan los diez idiomas en lugar de recurrir al inglés o al chino.
- Las fechas, los números y las palabras clave de búsqueda siguen el idioma de la interfaz.

## 0.1.0 (2026-12-13)

Primera versión estable de Tetra. Tetra es un explorador de archivos para Windows creado como una bifurcación de [Koimsurai/Arke](https://github.com/Koimsurai/Arke) — gracias al autor y a los colaboradores de Arke por la base rápida y sólida sobre la que se asienta. La numeración de versiones se reinicia en 0.1.0 para el propio Tetra; las compilaciones beta anteriores seguían la numeración de Arke (0.13.0-beta.x).

### Funciones nuevas

- Hasta cuatro paneles en paralelo (1, 2 horizontales, 2 verticales, 2x2, 3), cada uno con sus propias pestañas
- Grupos de favoritos, organizados libremente, además de una ventana emergente de favoritos al estilo de los marcadores del navegador con Ctrl+Alt+D
- Pestañas verticales, colores de pestaña y bloqueo de pestañas desde el menú contextual de la pestaña
- Columna del árbol de carpetas (Ctrl+Shift+E) que sigue al panel activo
- Cesta de archivos: reúne archivos de cualquier ubicación y suéltalos en su ventana mediante arrastrar y soltar
- Comparación de carpetas (Ctrl+Shift+D) con distintivos «Más reciente» / «Solo aquí»
- Bienvenida inicial con selección de idioma; los selectores de idioma muestran primero inglés, japonés, coreano y chino
- Actualizaciones automáticas firmadas: Tetra solo instala actualizaciones con una firma minisign válida de la propia clave de actualización de Tetra, con comprobaciones como máximo una vez al día

**Updating from a beta**

Las compilaciones beta (0.13.0-beta.13 y anteriores) confían en una clave de firma diferente, por lo que no pueden actualizarse automáticamente a 0.1.0. Descarga el exe de la página de la versión y sustituye manualmente tu `tetra.exe` actual una sola vez. A partir de 0.1.0, la actualización automática vuelve a funcionar.

## 0.12.3 (2026-12-10)

### Correcciones

- Los programas abiertos desde Arke después de que este se actualizara o se instalara ya no se cierran por sí solos (Firefox se cerraba segundos después): cuando el instalador inicia Arke, este vuelve a arrancar como desde el menú Inicio (#414)
- Con «La última carpeta» como ubicación de inicio, las pestañas ancladas vuelven a aparecer tras cerrar y volver a abrir Arke (#1107)
- El pegado de archivos copiados fuera de una máquina virtual espera mientras sigan llegando, incluso cuando la máquina virtual los escribe primero con otro nombre (#678)
- La opción de formato de fecha ahora muestra la hora como ejemplo, con el formato de fecha del PC, en lugar de una fecha fija
- La marca de Arke en la esquina superior izquierda y el espacio a su alrededor también permiten arrastrar la ventana, de modo que una ventana que haya quedado casi por completo fuera del borde derecho puede volver a arrastrarse hacia dentro (#1116)
- F2 justo después de hacer clic en un favorito de la barra lateral cambia el nombre del favorito, como en el Explorador de archivos, cuando no hay nada seleccionado en la lista (#1045)
- Al ejecutarse con otra cuenta, el tema «Sistema» de Arke se adapta al escritorio en el que se muestra, Configuración indica que el modo en segundo plano no se aplica en ese caso, y la configuración de inicio en ruso se muestra correctamente y puede encontrarse con más palabras en todos los idiomas (#1118)
- La lista de fuentes de Configuración tiene una barra de desplazamiento, como las demás listas largas (#1136)
- Ctrl+Up, Ctrl+Down, Ctrl+Home y Ctrl+End (y Ctrl+Left y Ctrl+Right en las vistas de iconos) mueven el cursor sin cambiar la selección, de modo que los elementos que no están juntos pueden seleccionarse desde el teclado con Ctrl+Space (#1160)
- Después de que Win+E abra Arke, soltar la tecla Windows ya no abre un lanzador configurado para abrirse únicamente con la tecla Windows, como Raycast (#1143)
- Al eliminar elementos a la Papelera de reciclaje en una unidad cuya papelera contiene muchísimos elementos, la operación ya no se queda en «Preparando» mientras Arke cuenta los elementos de la papelera: la eliminación se realiza mediante Windows hasta que finaliza el recuento, Cancelar funciona mientras tanto y un recuento interrumpido al cerrar Arke continúa desde ese punto la próxima vez (#1163)
- Eliminar permanentemente una carpeta grande como `node_modules` ya no mantiene la unidad tan ocupada que otros programas se bloqueen: Arke usa menos subprocesos simultáneos para eliminar cuando más subprocesos solo harían cola en la unidad, usa todos los subprocesos cuando la unidad puede seguir el ritmo y da prioridad al trabajo de disco de otros programas (#1032)
- Arke ya no impide mover, renombrar o eliminar una carpeta alegando que está «en uso» porque una pestaña o una carpeta expandida todavía muestra una carpeta contenida en ella (#1131)
- El primer clic con el botón derecho tras iniciar Arke ya no muestra dos veces los comandos de un programa en «Más opciones», una como filas y otra en su propio submenú, como ocurría con los de Bandizip (#941)
- Un archivo dentro de una versión anterior de un recurso compartido (una carpeta `@GMT-` de Versiones anteriores) se abre en su programa en lugar de tomarse por una carpeta (#1125)
- Extraer un archivo RAR mediante el tar propio de Windows ya no falla cuando tar solo advierte sobre entradas que pasó intactas y, cuando Arke no puede leer el flujo, el mensaje indica dónde se interrumpió en lugar de enumerar las advertencias de tar
- Inicio muestra los avisos de lo que se hace desde allí, como el de una unidad que no se pudo expulsar desde su tarjeta, que antes quedaba oculto tras ella
- Cuando no se puede expulsar una unidad porque un programa la está usando, el aviso ofrece Reintentar y «Expulsar con Windows», que permite a Windows preguntar si se desea forzarla, como hace la opción Expulsar del Explorador de archivos
- Los archivos arrastrados desde otro programa, como desde una carpeta zip en el Explorador de archivos, ya no se ignoran al soltarlos justo después de escribir en Arke (por ejemplo, al poner nombre a una carpeta nueva)
- Abrir un recurso compartido de red ya no indica que no se puede conectar cuando el recurso se abre correctamente, como en un PC cuyo cortafuegos o proxy rechaza la comprobación rápida del servidor que hace el propio Arke (#1161)
- Al editar el diseño, el Shelf ya no parece que pueda arrastrarse por separado: se mueve con Favoritos, y arrastrarlo no hacía nada (#1027)
- Cambiar el nombre de varios elementos a la vez los nombra como el Explorador de archivos: sin números cuando no hay dos con la misma extensión y, en caso contrario, con numeración independiente para cada extensión (#1173)
- La firma de una actualización descargada se comprueba de nuevo justo antes de instalarla, también cuando ha esperado a un reinicio
- El servicio de indexación en segundo plano excluye las mismas carpetas de sus cambios en tiempo real que de su listado inicial, y envía solo tu propio perfil cuando no puede determinar dónde están los perfiles
- Las ubicaciones WebDAV siguen por sí mismas las redirecciones de un servidor, solo dentro del mismo servidor, y nunca de https a http
- Las contraseñas recordadas de ubicaciones SFTP y WebDAV se guardan según el esquema, el nombre de usuario, el servidor y el puerto de la ubicación, no solo según el servidor. Una contraseña guardada antes se mantiene si solo hay una ubicación guardada en su servidor; de lo contrario, se solicita de nuevo una vez
- Los elementos que un servidor SFTP o WebDAV o un teléfono enumera con un nombre no válido (vacío, `..`, o con `/` o `\`) se omiten, y la eliminación de una carpeta en un servidor solo se adentra en la propia carpeta
- La extracción se detiene con «disco lleno» antes de que pueda dejar la unidad sin espacio, y un elemento que contiene más de lo que indica su archivo detiene la extracción en ese punto
- Arrastrar el cuadro de búsqueda de la barra de título también mueve la ventana en Inicio, la Papelera de reciclaje y Configuración, como lo hace en una carpeta
- Maximizar o cambiar el tamaño de la ventana en Inicio, la Papelera de reciclaje o Configuración mantiene centrado el cuadro de búsqueda de la barra de título, en lugar de dejarlo donde estaba antes
- Lo que Arke acaba de crear, copiar o mover a la carpeta mostrada aparece en ella incluso cuando Windows no notifica el cambio, en lugar de aparecer solo después de pulsar F5 (#1130)
- En la vista Iconos con agrupación, un cuadro de selección dibujado muy abajo en una carpeta larga selecciona los elementos que hay bajo él, no los que están una fila o más arriba (#1182)
- Al recorrer imágenes en Quick Look con las teclas de dirección, la imagen mostrada se mantiene hasta que la siguiente está lista, sin destellos en blanco o negro entre ellas (#1184)
- Bibliotecas que usa el inicio de sesión de SFTP actualizadas con las últimas correcciones
- Con "Expandir carpetas en la lista" activado, las carpetas dentro de una carpeta expandida muestran su tamaño en la vista Detalles en lugar de un espacio en blanco (#1193)

## 0.12.2 (2026-12-09)

### Correcciones

- El exe ocupa unos 3 MB menos
- Un comando del menú de Windows sigue ejecutándose cuando la extensión de menú de otro programa se ha bloqueado con el menú abierto, en lugar de indicar que el menú de Windows se cerró (#949)
- Al copiar o mover un archivo de más de 4 GB a una unidad FAT32, se indica que FAT32 no puede contenerlo, en lugar de mostrar un código de error (#1015)
- Con "Abrir carpetas en Arke" activado, `control fonts` abre la página de fuentes en lugar de Documentos (#1003), y las ubicaciones que Arke deja en manos del Explorador de archivos, como las carpetas de un teléfono, ya no vuelven a Arke (#913)
- Lectores de pantalla: al pulsar Extraer sin contraseña, el foco vuelve al campo de contraseña, y se lee en voz alta un error al desinstalar Arke
- "Más opciones" en un archivo también incluye los comandos de aplicaciones que Windows omite en su menú clásico aunque son para todos los archivos, como el análisis de Bitdefender, que solo tenían las carpetas (#809), o los de Kaspersky y QQ (#1047)
- Win+E debería abrir Arke en más PC en los que Windows lo envía directamente al Explorador de archivos: Arke ahora también se guía por la pulsación de la tecla Windows que detectó por sí mismo. Si el Explorador de archivos sigue abriéndose, el registro indica si la E llegó a Arke (#34)
- Cerrar la última ventana o salir durante una copia o un movimiento ya no interrumpe la operación ni deja un archivo dañado: Arke la finaliza y después sale (#1078)
- Con Idioma establecido en Sistema, Arke sigue el idioma de visualización de Windows en lugar del formato regional. Si ambos son distintos en tu PC, el idioma de Arke cambia; elige uno en Configuración para conservar el anterior (#1076)
- Si no tienes permiso para abrir una carpeta, se muestra un aviso en lugar de un número de error (#1069)
- Se puede iniciar sesión en ubicaciones SFTP con un archivo de clave RSA (formato OpenSSH o PEM sin cifrar, de 2048 bits o más) (#1030)
- Arke ejecutado como administrador con la contraseña de otra cuenta sigue ejecutándose como esa cuenta, en lugar de volver a iniciarse como la cuenta que tiene la sesión iniciada (#1036)
- Los iconos de carpeta personalizados y otros iconos ya no tienen un borde blanco (#1093)
- Las unidades ocultas por la directiva de Windows (NoDrives) también se ocultan en Arke, como en el Explorador de archivos (#1088)
- Las secciones de la barra lateral colocadas debajo de las pestañas se sitúan justo debajo de estas, en lugar de en la parte inferior de la ventana (#1091)
- Abrir en Terminal abre Windows Terminal incluso cuando su alias wt.exe está desactivado, y PowerShell 7 antes que Windows PowerShell cuando no hay Windows Terminal (#1094)
- Eliminar permanentemente una carpeta con muchas subcarpetas, como `node_modules`, es varias veces más rápido en un SSD: 60,000 archivos en 6,000 carpetas tardaron en eliminarse 3 s en lugar de 21 en un PC de prueba (#1032)
- Arke consulta mucho menos a menudo a los clientes de sincronización, como Nutstore, por los archivos de una carpeta en la nube, algo que podía mantenerlos ocupados y ralentizar la apertura de archivos allí por parte de otros programas (#1059)
- Vaciar la Papelera de reciclaje y Restaurar todo en la barra lateral piden confirmación allí mismo, en lugar de abrir primero la Papelera de reciclaje (#1057)
- "Mantener siempre en este dispositivo" y "Liberar espacio" funcionan en archivos con rutas muy largas (#1010), y se reintentan durante unos instantes cuando el programa de sincronización los rechaza (#1035)
- Una copia que Windows aún está finalizando muestra "Finalizando…" en lugar de "100% completado" (#1058)
- El menú contextual omite el submenú de un programa cuando todo lo que contiene ya está en el menú de al lado, como el de Bandizip (#941)
- Al cambiar el nombre de un elemento de la barra lateral, su icono ya no se desplaza, y al hacer clic en cualquier otro lugar se conserva el nuevo nombre (#1045)
- Los favoritos ya no se atenúan al desplazarse sobre la barra lateral (#1055)
- Las carpetas del teléfono con muchos archivos se abren mucho más rápido, y las fotos y los vídeos de un teléfono muestran miniaturas (#1009)
- Las imágenes y los archivos PDF para los que Arke no puede crear una miniatura muestran la que genera Windows o un programa de miniaturas instalado (#751)
- Los archivos arrastrados desde un chat de WeChat ya no llegan como de solo lectura (#482)
- La flecha de los accesos directos es tan pequeña como en el Explorador de archivos en los iconos medianos y más grandes (#851)
- Excluir una carpeta de la búsqueda ya no la detiene: el índice sigue respondiendo mientras se actualiza, y la lista de carpetas ocupadas en Configuración se mantiene donde está
- El mensaje de progreso de una copia o un movimiento muestra primero el tiempo restante, para que nunca se trunque, y al hacer clic en él se abre la lista de operaciones de archivos
- La configuración de Apariencia es más clara: el nombre del color de énfasis aparece junto al título en lugar de junto a Personalizado (#957), y el tono de fondo que coincide con el área de archivos lo indica (#960)
- Las imágenes y los iconos ampliados por encima de su tamaño original ya no presentan una línea tenue en el borde
- Configuración › Búsqueda encuentra carpetas para excluir por nombre: escribe parte de él y elige la carpeta, o pega una ruta
- Las ubicaciones de red que apuntan a un servidor completo aparecen en la barra lateral y se abren en sus recursos compartidos (#938)
- Al pegar archivos copiados fuera de una máquina virtual, la operación espera hasta que hayan llegado, en lugar de fallar (#678)
- Un escudo en la barra de título indica cuándo Arke se ejecuta como administrador y explica por qué las carpetas se abren entonces en ventanas propias (#955)
- Cerrar Arke ya no deja un error "Invalid window handle" en el registro (#934)
- En chino simplificado, el nombre de un archivo de texto nuevo ya no contiene un espacio (#921)
- El menú contextual de un archivo ya no incluye "Agregar a favoritos" de Windows, que lo agrega a Inicio del Explorador de archivos y no a los favoritos de Arke (#666)

## 0.12.1 (2026-12-08)

### Correcciones

- El menú contextual ya no muestra lo mismo dos veces: Nuevo y Abrir en Terminal de Windows salen de Más opciones, ya que el menú de Arke tiene los suyos, y si un programa agrega una misma fila de dos maneras, solo se muestra una vez. Nuevo ahora también incluye los tipos que agregan las aplicaciones de Store, como la imagen de mapa de bits de Paint, y Nuevo › Acceso directo abre el asistente de Windows en lugar de dejar un acceso directo vacío (#702) (#853) (#941)
- Cerrar una ventana libera la memoria que usaba. Cada ventana cerrada con su botón de cierre o Alt+F4 conservaba unos 30 MB de memoria y 90 MB de memoria gráfica mientras Arke seguía ejecutándose en la bandeja (#986) (#658)
- La vista previa de un archivo de texto con líneas muy largas, como un archivo JSON en una sola línea, es fluida (#951)
- Correcciones menores: los archivos soltados sobre una carpeta en los resultados de búsqueda van a esa carpeta; una copia pegada junto al original queda seleccionada; Esc cancela un arrastre con Ctrl presionado; Shift+Left y Shift+Right amplían la selección en las vistas de iconos (#990); al cambiar el nombre con las extensiones ocultas se quitan los espacios escritos al final (#998); la ventana se puede mover mientras se muestra una pregunta (#996); los botones de la barra lateral ya no se superponen a las pestañas de arriba (#985); Configuración muestra Win+E como desactivado mientras Arke no abre carpetas; un inicio lento ya no abre una segunda ventana (#933)
- Antes de eliminar en la Papelera de reciclaje, se comprueba que tu carpeta en ella sea realmente tuya, no un vínculo ni de otro usuario y, de lo contrario, se deja la eliminación en manos de Windows. Esto importa en un PC que usan varias personas
- Mover y copiar archivos hacia y desde servidores SFTP y WebDAV es más seguro: los archivos cuyos nombres son iguales en Windows (A.txt y a.txt) llegan todos con un nombre propio, el archivo que se sustituye se conserva hasta que el nuevo está completo y una carpeta movida solo se elimina cuando se ha copiado todo lo que contiene
- `arke --restore-explorer` también funciona desde una copia portable, para cuando se eliminó el Arke que abría las carpetas
- Arke abre una ventana más rápido mientras se ejecuta en segundo plano: vuelve a la velocidad máxima en cuanto se solicita una ventana (#933)
- Cancelar una copia o un movimiento detiene la operación de inmediato, incluso a mitad de un archivo grande (#1005)
- Una ubicación de red que contiene un acceso directo a sí misma se abre, en lugar de saltar una y otra vez entre dos carpetas (#1007)
- El registro usa la hora del PC en lugar de UTC y explica por qué Win+E abrió el Explorador de archivos (#34)
- Windows copia en su lugar los archivos que el software de seguridad impide leer a la copia rápida de Arke, antes de que Arke solicite permiso de administrador (#993)
- La opción Copia rápida explica lo que hace (#961)
- Los lectores de pantalla anuncian cada opción del cuadro de diálogo de nombres ya en uso e indican que Continuar inicia la copia o el movimiento
- Se abren los archivos comprimidos divididos: conjuntos .7z.001 y .zip.001, y archivos .zip con partes .z01

## 0.12.0 (2026-12-07)

### Destacados

- **Editor de diseño**: En el nuevo editor de diseño se pueden arrastrar los botones de la barra del panel y las secciones de la barra lateral directamente en la ventana. Todo lo que ocultes se puede recuperar. (#521, #614, #646, #648) <!-- media: layout-editor -->
- **Vista Fotos**: Una nueva vista Fotos (Ctrl+Shift+9) dispone las imágenes en columnas compactas, respetando sus proporciones y sin recortar ninguna. (#289) (#962) <!-- media: photo-wall -->
- **Nuevos idiomas**: Arke ahora también está disponible en ruso, francés y coreano, siguiendo el idioma de visualización de Windows o tu elección en Configuración. (#877) (#906) (#631) <!-- media: languages -->
- **Una nueva Configuración**: Configuración ahora tiene once páginas más ordenadas que marcan lo que has cambiado, con un botón ↺ para restablecer cada opción. <!-- media: settings -->

### Funciones nuevas

- La API de integración tiene un nuevo comando `search`: los scripts y lanzadores pueden buscar en todo el equipo con la sintaxis de búsqueda de Arke y obtener las rutas coincidentes, en el orden en que las enumera la búsqueda de Este equipo (#432).
- El menú contextual de una pestaña tiene "Cerrar pestañas a la derecha" (con las pestañas en la barra lateral, "Cerrar pestañas hacia abajo") y "Cerrar pestañas duplicadas", que cierra las pestañas que muestran la misma carpeta que una pestaña anterior, conservando la primera de cada grupo (y la pestaña en la que estás); las pestañas ancladas permanecen abiertas con ambas opciones. Al cerrar varias pestañas seguidas con el ratón en la barra de pestañas, las demás conservan su ancho hasta que el puntero sale de la barra, de modo que el botón de cierre de la siguiente pestaña queda justo debajo del puntero. Se puede dar un nombre propio a una pestaña anclada desde su menú contextual (Cambiar nombre): se muestra en lugar del nombre de la carpeta, se conserva con el anclaje y un nombre vacío restaura el nombre de la carpeta. Al pasar el puntero por una pestaña anclada se muestra su nombre completo, y un lector de pantalla la anuncia como anclada. (#457) (#440) (#488) (#873)
- La vista predeterminada para las pestañas nuevas de Configuración ahora ofrece iconos extragrandes, grandes, medianos y pequeños, además de Detalles y Columnas (#477)
- Una columna Dimensiones para la vista Detalles, desactivada de forma predeterminada: haz clic con el botón derecho en el encabezado (o usa Configuración) para mostrar el ancho y el alto de cada imagen, como "4000 × 3000". Se puede ordenar por número de píxeles, y los tamaños se leen en segundo plano de las cabeceras de las imágenes, solo para las filas visibles (#151)
- Un nuevo interruptor en Configuración › Menú contextual coloca los elementos que agregan Windows y otros programas en el propio menú principal, bajo una línea, en lugar de dentro de "Más opciones": las filas propias de Arke se muestran de inmediato, unas filas vacías reservan el sitio de las demás mientras se leen, para que el menú no salte, y la primera vez una franja superior indica que se pueden anclar. "Más opciones" ahora también incluye los comandos que las aplicaciones agregan solo al nuevo menú contextual de Windows 11, como "Examinar" de un antivirus, y ya no repite "Abrir en Terminal" de Windows, que el menú de Arke ya tiene; los comandos de menú contextual que bloqueaste para el Explorador de archivos (en Shell Extensions\Blocked, como hacen las herramientas de menús contextuales) también quedan fuera. Como en el Explorador de archivos, enumera los comandos de Windows que solo se muestran con Shift, como "Abrir ventana de comandos aquí", únicamente cuando el menú se abre con Shift presionado (un clic derecho o Shift+Menu); Shift+F10 abre el menú habitual. (#809) (#702) (#731)
- El programa de vista previa de Space tiene una nueva opción "Mensaje al cambiar la selección": mientras su vista previa está abierta, al pasar a otro archivo se envía ese mensaje a la canalización del programa (con el nuevo archivo como `{file}`), de modo que la vista previa sigue a la selección.
- En las vistas de iconos (iconos medianos y mayores), una carpeta que contiene imágenes ahora muestra las dos primeras dentro de su icono, como hace el Explorador de archivos. Solo se leen los discos locales y no cambia nada con "Mostrar miniaturas" desactivado. (#324) (#705)
- Más archivos muestran miniaturas: los libros EPUB muestran su portada; las imágenes muy grandes (como un PNG de 70 MB), una miniatura en lugar de un icono simple; y los archivos de tipos para los que Windows tiene un proveedor de miniaturas, como los documentos de Word y Excel con macros habilitadas, los dibujos de Visio y las fuentes, muestran su miniatura en las vistas de iconos, como en el Explorador de archivos; si Windows no genera ninguna miniatura para un archivo, este conserva su icono. (#748) (#824) (#777)
- Con el servicio en segundo plano instalado, la búsqueda en Este equipo encuentra archivos y carpetas de OneDrive y Dropbox, incluidos los que solo están en línea, sin descargar nada. La búsqueda global ya no vuelve a enumerar una carpeta cada vez que se produce un cambio en ella: una carpeta enorme a la que un programa sigue agregando archivos (cientos de miles) se revisa aproximadamente una vez por minuto en lugar de cada pocos segundos, lo que acaba con la actividad constante del disco y las fluctuaciones de memoria, y los archivos nuevos que aparecen en ella se siguen encontrando de inmediato. Configuración › Búsqueda ahora muestra el estado de un índice: cuántos elementos contiene cada unidad, cuándo se modificó por última vez y las carpetas que más han cambiado en la última hora, cada una con un botón para excluirla de la búsqueda. (#827) (#884)
- Arke ahora también está disponible en ruso, francés y coreano, siguiendo el idioma de visualización de Windows o tu elección en Configuración. (#877) (#906) (#631)
- En el editor de diseño, la lista de archivos se atenúa, cada región que se puede organizar recibe un área con contorno y etiqueta, cada botón de navegación se puede mover entre la fila superior de la barra lateral y la barra del panel y, con las pestañas arriba, dos imágenes permiten elegir si la barra de pestañas se coloca en la barra de título. Los elementos ocultos quedan atenuados en su sitio y se recuperan con un clic, y una papelera roja oculta lo que se suelta en ella e indica lo que no puede aceptar. Listo mantiene los cambios, Esc o Cancelar deshace todas las modificaciones y Restablecer todo restaura el diseño completo. Se puede abrir con el lápiz junto a Actualizar, "Editar diseño…" en el menú de un botón de la barra del panel o "Editar diseño" en la paleta de comandos; también funciona con el teclado.
- En el nuevo editor de diseño se pueden arrastrar los botones de la barra del panel y las secciones de la barra lateral directamente en la ventana. Todo lo que ocultes se puede recuperar. (#521, #614, #646, #648)
- En el editor de diseño, la barra del panel muestra todos los botones en su sitio y se puede previsualizar su aspecto sin nada seleccionado, con archivos seleccionados o en vista dividida; se muestran ambos paneles de una pestaña dividida, los elementos arrastrados conservan su aspecto mientras los demás se deslizan para apartarse y, al señalar un elemento, su nombre aparece justo debajo. Sin el editor, haz clic con el botón derecho en un botón de la barra del panel para Mover a la izquierda, Mover a la derecha y Ocultar, o en el encabezado de una sección de la barra lateral (incluidas las pestañas) para Mover hacia arriba y Mover hacia abajo, o pulsa Shift+Alt con Left o Right, o Up o Down, sobre él; las secciones movidas debajo de las pestañas obtienen una lista propia bajo ellas. Atrás, Adelante y Actualizar se pueden mover de la fila superior de la barra lateral al inicio de la barra de cada panel, donde los botones de cada panel recorren su propio historial: haz clic con el botón derecho en Atrás o Adelante y elige "Mover a la barra del panel" ("Mover a la barra lateral" los trae de vuelta), y Actualizar se puede ocultar desde su menú contextual. Las teclas y los comandos de menú de un botón oculto siguen funcionando; los botones ocultos se recuperan desde "Mostrar elementos ocultos" en el menú contextual de la barra del panel, y las secciones ocultas desde el mismo elemento en los menús contextuales de la barra lateral, lo que sustituye a las casillas de Configuración › Barra lateral e Inicio, y "Restablecer barra del panel" y "Restablecer secciones de la barra lateral" los devuelven a su estado anterior, con Deshacer. Configuración › Apariencia tiene Editar diseño, Restablecer diseño (con Deshacer) y los elementos ocultos en las barras de herramientas y la barra lateral, cada uno con un botón Mostrar, y "Editar diseño…" también está en el menú contextual del espacio vacío de la barra lateral, del espacio vacío de la barra de pestañas y de toda la barra del panel; Restablecer todo en Configuración conserva la disposición. Con las pestañas arriba y todas las secciones de la barra lateral ocultas, la barra lateral desaparece: Configuración pasa a la fila de título y los botones de navegación a la barra del panel, incluido el de Inicio. (#614, #646) (#521, #648) (#707)
- Al escribir en la lista de archivos con un método de entrada de chino, japonés o coreano, ahora se salta a un elemento coincidente, como en el Explorador de archivos: el texto que se compone aparece en un pequeño cuadro bajo el elemento seleccionado, y el texto que se confirma selecciona el primer elemento cuyo nombre comienza con él.
- Shift+Alt con las teclas de flecha mueve un favorito de Inicio o de la barra lateral, o un comando anclado en Configuración › Menú contextual, adonde iría con la tecla de flecha sola: una posición o una fila hacia arriba o hacia abajo entre las tarjetas de Inicio. Shift+Alt+Home o End lo mueve al primer o último lugar. El foco del teclado permanece en él y los lectores de pantalla anuncian su nueva posición. En Configuración › Menú contextual, también se puede acceder con Tab a los comandos de Windows anclados y a los programas de "Abrir con", y eliminarlos con Delete, como hace su botón Quitar; después, el foco pasa a la fila siguiente. (#836)
- El menú contextual de una carpeta y la paleta de comandos ahora tienen "Abrir en panel dividido", que abre la carpeta en el otro lado de la pestaña y divide primero la pestaña si no lo está; el comando no tiene ningún atajo de teclado hasta que le asignas uno en Configuración
- El "Abrir con" del menú contextual de un archivo es un submenú, como en el Explorador de archivos: las aplicaciones que Windows ofrece para el tipo de archivo, las aplicaciones que agregaste en Configuración y luego "Elegir otra aplicación"; conserva su tecla de acceso, y el "Abrir con" propio de Windows ya no se repite en "Mostrar más opciones". El "Nuevo" de una carpeta enumera lo mismo que el del Explorador de archivos: Carpeta, Acceso directo (el asistente de accesos directos de Windows) y todos los tipos de archivo que agregan los programas, como documentos de Word o libros de Excel, y el nuevo archivo inicia el cambio de nombre, como siempre ha ocurrido con el documento de texto. Las letras del menú coinciden con las del Explorador de archivos: Abrir con H, Copiar ruta A, Agregar a favoritos Q, Abrir o Mostrar en el Explorador de archivos de Windows X en todas partes, y en "Nuevo", Carpeta F y Acceso directo S; Agregar a la estantería pasa a L. Como en el Explorador de archivos, la fila de botones Cortar, Copiar, Cambiar nombre y Eliminar está arriba cuando el menú se abre hacia abajo y abajo cuando tiene que abrirse hacia arriba, para que siempre quede junto al puntero. Los iconos de anclaje situados junto a los comandos anclados en la parte superior del menú solo se muestran en la fila bajo el puntero o el foco del teclado, en lugar de una columna de iconos de anclaje a lo largo del menú. (#821) (#735) (#702) (#671) (#822)
- Al pegar con una imagen o texto en el portapapeles (y ningún archivo), ahora se crea un archivo nuevo en la carpeta: un .png si hay una imagen o un .txt UTF-8 si hay texto, con la fecha y la hora como nombre (#675)
- La barra de direcciones ahora termina en un botón ⌄ (también Alt+Down o F4 mientras se escribe una ruta) que muestra las últimas 20 carpetas que has visitado o cuya ruta has escrito, empezando por la más reciente y sin repetir ninguna, con una fila para borrarlas
- En la vista Fotos, la barra superior muestra el mes en el que estás y abre una lista de meses para saltar a ellos; los años aparecen a lo largo de la barra de desplazamiento mientras te desplazas; Ctrl+wheel cambia el tamaño de las imágenes; al renombrar, eliminar o añadir imágenes, solo se mueve la columna en la que se encuentran, y la vista y el tamaño de las imágenes se recuerdan para cada carpeta (#289)
- Una nueva vista Fotos (Ctrl+Shift+9) organiza las imágenes en columnas compactas, respetando su forma original y sin recortar ninguna. (#289) (#962)
- El texto del panel de vista previa y de Quick Look se puede seleccionar con el ratón (arrastrar, doble clic en una palabra, Shift+click) y copiar con Ctrl+C o un clic con el botón derecho: archivos de texto y código, Markdown y el texto de documentos de Word y diapositivas. La vista previa de Markdown y Quick Look también muestran las imágenes a las que un archivo hace referencia mediante una ruta dentro de su propia carpeta (`![](img/a.png)`, `<img src="a.png">`); las imágenes web, las rutas que salen de la carpeta y las imágenes que faltan o son demasiado grandes siguen mostrando su descripción. El panel de vista previa muestra el tamaño de una carpeta seleccionada, con todo lo que contiene, calculado en segundo plano ("Calculando…" mientras tanto) incluso cuando "Calcular tamaños de carpeta" está desactivado, y los detalles inferiores se pueden plegar con el botón junto a "Información", para que la vista previa ocupe todo el panel; Arke recuerda la elección. (#273) (#554) (#180)
- La tarjeta General de la ventana Propiedades ahora muestra las dimensiones de una imagen y adónde apunta un vínculo simbólico o un punto de unión, y las dos columnas de tarjetas se equilibran para que la más corta no deje un espacio vacío. En Propiedades, "Cambiar..." junto a "Se abre con" ahora permite elegir la aplicación predeterminada para ese tipo de archivo, como en el Explorador de archivos, en lugar de abrir el archivo. (#830)
- Quick Look ahora reproduce archivos de audio como hace con los vídeos, con una barra para reproducir y pausar, la posición y la duración, y su ventana se puede redimensionar arrastrando los bordes: Arke recuerda el tamaño, y un doble clic en un borde devuelve ese lado al modo automático. Left y Right ahora siempre van al archivo anterior y al siguiente en todas las vistas, como en Fotos de Windows (Up y Down siguen moviéndose por filas en la vista de iconos), y la sugerencia de la parte inferior lo indica; al pasar a otro archivo con las teclas de dirección, se comunican a los lectores de pantalla sus detalles (tipo, tamaño), como al abrir Quick Look, no solo su nombre. Se puede hacer clic en la lista de elementos que Quick Look muestra para una carpeta: se cierra Quick Look, se entra en esa carpeta y se selecciona el elemento, como hace la lista del panel de vista previa. Quick Look también es un comando en Configuración > Métodos abreviados de teclado, con Space y Shift+Space como teclas predeterminadas; quítalas allí para evitar que Space abra Quick Look. (#546) (#795) (#508)
- Los archivos raw de cámara (CR2, CR3, NEF, ARW, DNG, RAF, ORF, RW2 y otros) muestran la vista previa que incorporan como miniatura, en el panel de vista previa y en Quick Look, junto con la cámara y la exposición, sin necesidad de tener instalado ningún códec raw (#333)
- La Papelera de reciclaje funciona más como una carpeta: sus elementos muestran miniaturas e iconos de archivo como los archivos de otras ubicaciones, se pueden seleccionar arrastrando un rectángulo de selección desde un espacio vacío y se pueden arrastrar a una carpeta (en una pestaña, la barra lateral o el escritorio) o cortar y pegar en ella para restaurarlos allí, como en el Explorador de archivos. Responde a las mismas teclas que una carpeta: Home, End, Page Up y Page Down permiten desplazarse por sus elementos, Shift+Delete elimina permanentemente (con la misma confirmación), el menú de sus elementos tiene teclas de acceso (D para Eliminar permanentemente, también con Shift), y en el cuadro de confirmación Left y Right se mueven entre los botones e Y o N sirven para responder. La fila Papelera de reciclaje de la barra lateral tiene "Vaciar papelera de reciclaje" y "Restaurar todo" en su menú contextual; ambos piden confirmación antes, como los botones de la página. Vaciarla justo después de eliminar archivos espera un momento a que el sistema suelte los archivos que aún retiene, en lugar de mostrar "acceso denegado", indica cuántos elementos se eliminaron y cuántos no se pudieron eliminar, y te indica que lo vuelvas a intentar en un momento si alguno sigue en uso. (#372) (#812) (#739) (#795) (#844) (#679) (#899)
- El menú contextual de un resultado de búsqueda tiene "Abrir ubicación del archivo" (en esta pestaña, con el elemento seleccionado) y "Abrir ubicación del archivo en una pestaña nueva"; al seleccionar resultados de varias carpetas, la opción de pestaña nueva abre cada carpeta en su propia pestaña, hasta 8 (#487) (#695)
- Configuración › Apariencia tiene tres mosaicos de tema (Claro, Oscuro, Sistema), con "Estilo oscuro" debajo para elegir qué tema oscuro usan Oscuro y Sistema, una fila de muestras redondas de color de énfasis, con "Personalizado" para abrir la franja de tonos y el código de color, y una única tarjeta "Fondo de ventana" para el material y el tinte. Los ajustes modificados también se pueden restablecer desde su menú contextual, una página completa con "Restablecer esta página" o todo con "Restablecer todo a los valores predeterminados" en General, que pide confirmación antes y se puede deshacer; se conservan los favoritos, el menú contextual, los métodos abreviados, las exclusiones de búsqueda y el modo en que Arke funciona con Windows (apertura de carpetas, Win+E, el menú Inicio, arranque al iniciar sesión y ejecución en segundo plano).
- Configuración ahora tiene once páginas más ordenadas que marcan lo que has cambiado, con un ↺ para revertir cada cambio.
- Ahora hay un comando "Mostrar u ocultar extensiones de nombre de archivo": encuéntralo en la paleta de comandos o asígnale un método abreviado en Configuración > Métodos abreviados de teclado (no tiene ninguno de forma predeterminada). (#880)
- Al hacer clic en el recuento de elementos de la barra de estado, ahora se muestra el tamaño de la carpeta: primero el tamaño de los archivos que contiene y, después, el total con sus subcarpetas una vez calculado en segundo plano. Haz clic de nuevo para ocultarlo. (#775)
- Con las pestañas en la parte superior, la franja de pestañas puede colocarse en la barra de título: las pestañas, "+" y el botón Espacios de trabajo comparten la fila con los botones de la ventana, la búsqueda se traslada al cuadro de ruta (su lupa o Ctrl+F lo convierten en el cuadro de búsqueda), se muestra una lista "Todas las pestañas" cuando las pestañas ya no caben y el botón que devuelve las pestañas a la barra lateral está en la fila del título. Atrás, Adelante y Actualizar también pueden colocarse al principio de la barra de título. Allí las pestañas mantienen su ancho normal en lugar de estrecharse junto a un amplio espacio vacío, y Configuración, Inicio y la Papelera de reciclaje muestran su cuadro de búsqueda donde una pestaña de carpeta tiene el cuadro de ruta; en los demás casos, el cuadro de búsqueda de las páginas se sitúa donde está el de una pestaña de carpeta, con el mismo ancho, de modo que al cambiar de pestaña permanece en el mismo lugar.
- Al subir desde la raíz de una unidad (C:\) con el teclado, ahora se abre Inicio con el foco del teclado en esa unidad, para que un lector de pantalla anuncie el lugar en el que estás, y el botón Subir ya no está deshabilitado allí. Nuevo comando "Ir a Inicio" en la paleta de comandos, al que puedes asignar un método abreviado en Configuración › Métodos abreviados de teclado. (#878)
- La guía de configuración ahora es una página de bienvenida, la primera pestaña en el primer inicio de Arke, con lo que la mayoría quiere ya seleccionado: el botón Comenzar lo aplica todo de una vez (los hábitos del Explorador de archivos, el aspecto y tus carpetas de Acceso rápido como favoritos; nada cambia en Windows a menos que lo elijas) y la pestaña se convierte en Inicio, mientras que Personalizar muestra todas las opciones en la misma página, ahora con la ubicación de las pestañas. Configuración › Acerca de y actualizaciones › Página de bienvenida permite volver a abrirla.
- Novedades ahora encabeza cada versión con sus aspectos destacados en tarjetas, cada una con una imagen, y agrupa debajo, en secciones plegables, las demás funciones nuevas y correcciones, indicando cuántas hay. Solo se abre automáticamente después de una actualización que incluya aspectos destacados (también cuando se omitió la versión que los tenía); después de otras actualizaciones, un aviso en la esquina indica que Arke se ha actualizado y permite abrirla.
- Los espacios de trabajo son más fáciles de encontrar: el menú contextual de una pestaña y el menú del encabezado Pestañas tienen "Guardar pestañas como espacio de trabajo…" y muestran la lista de espacios de trabajo guardados, que se abren con un solo clic. Un espacio de trabajo nuevo recibe el nombre de sus pestañas ("Descargas + 2") en lugar de "Espacio de trabajo", y se puede renombrar; uno guardado puede actualizarse con las pestañas que hay abiertas mediante "Actualizar con las pestañas actuales", junto a Renombrar y Eliminar en su fila del panel Espacios de trabajo, y la notificación emergente ofrece Deshacer, pero los espacios de trabajo siguen sin cambiar nunca por sí solos. Un espacio de trabajo guardado también recuerda qué carpetas estaban expandidas en la lista Detalles ("Expandir carpetas en la lista") y las vuelve a expandir al abrirse. (#445) (#760)

### Correcciones

- Un archivo movido del escritorio a una carpeta en Arke ya no deja su icono en el escritorio, y las ventanas del Explorador de archivos y el escritorio ahora se actualizan de inmediato cuando el propio Arke mueve, copia, elimina, renombra o crea elementos (#831)
- Configuración › Acerca de y actualizaciones: "Novedades de esta versión" y "Mostrar novedades después de actualizar" ahora están justo debajo de la tarjeta de actualización, y la descripción de la última indica que solo abre una pestaña para las versiones con aspectos destacados; la ruta de descarga, el archivo de configuración y la desinstalación son filas simples bajo "Red y ubicaciones de archivos", y la fecha de la última comprobación se escribe con el mismo formato que la lista de archivos usa para las fechas en tu idioma. En Configuración › Navegación, "Barra de estado bajo la lista" es una fila independiente en lugar de una línea bajo "Mostrar casillas de verificación".
- El color de énfasis "Windows" ahora es el que muestra Configuración de Windows, en lugar de una mezcla más oscura, y se actualiza cuando este cambia con el fondo de pantalla. (#958)
- Las teclas Browser Back y Browser Forward, y los gestos de retroceso y avance del software de ratón y gestos, ahora permiten ir hacia atrás y hacia delante como Alt+Left y Alt+Right (#472)
- Pegar desde el historial de un administrador del portapapeles (como Ditto o CopyQ) ahora funciona en Arke: el elemento se pega en el cuadro de texto con el foco o en la lista de archivos, en lugar de que no ocurra nada.
- Ahora puedes arrastrar un rectángulo de selección desde un espacio vacío en la columna actual de la vista de columnas para seleccionar varios elementos. (#797)
- Mantener pulsada la tecla Ctrl y después arrastrar uno de varios elementos seleccionados los copia todos, como en el Explorador de archivos, no solo el que está bajo el puntero.
- La copia de archivos ahora es visible: los elementos copiados parpadean brevemente. Los elementos cortados también permanecen atenuados en la columna izquierda de la vista de columnas después de abrir una carpeta junto a ellos
- "Extraer en name\" ya no añade una segunda carpeta cuando el archivo comprimido ya contiene una sola carpeta: su contenido va directamente a "name\"". Los conjuntos RAR nombrados con la regla "último número + 1" de WinRAR (como `name.1.rar` y `name.2.rar`) ahora se extraen con todos sus volúmenes, y en Windows 10, al extraer un archivo RAR, 7z o tar de xz / bzip2 / zstd, se indica que Windows 10 no admite el formato, en lugar de sugerir que el archivo podría estar dañado; "Abrir con la aplicación predeterminada", junto a él, pasa el archivo al programa que Windows tenga asociado para él. (#450) (#858)
- Un archivo de un tipo que Windows abre con Arke (un .7z configurado para abrirse con Arke) ahora se muestra seleccionado en su carpeta con una nota, en lugar de que Arke abra ventana tras ventana hasta bloquearse; y una solicitud que no deja de rebotar entre Arke y el Explorador de archivos en pocos segundos se ignora
- Un archivo reciente en Inicio ahora tiene "Quitar de archivos recientes" en su menú contextual, como en el Explorador de archivos: lo quita de la lista de inmediato. (#696)
- La vista de iconos ahora centra su cuadrícula: el espacio a la izquierda de la primera columna de iconos es igual al espacio a la derecha de la última, en lugar de unos 5 px a la izquierda y 30 px a la derecha. (#854)
- La ventana de candidatos del método de entrada se muestra bajo el cuadro de búsqueda y el cuadro de la pestaña nueva al empezar a escribir en ellos cuando están vacíos, en lugar de en una esquina de la pantalla. (#876)
- Escritorio, Descargas, Documentos, Imágenes, Música y Vídeos muestran sus propios iconos en la lista de archivos, también después de moverlos a otra unidad, en lugar de una carpeta genérica (#915)
- Los informes de problemas ahora incluyen el registro de antes del último reinicio de Arke y muchas más líneas recientes, de modo que lo ocurrido unos minutos antes sigue estando ahí. En compilaciones antiguas de Windows 10, el registro ya no recibe una línea de error por cada ventana que se abre o se cierra, y las líneas de error de la capa de ventanas ahora indican de qué archivo proceden.
- Una ventana que estaba maximizada al cerrar Arke por última vez ahora se abre maximizada de inmediato, sin aparecer primero con el tamaño predeterminado (#244)
- Con "Seleccionar un elemento cuando el puntero se detenga sobre él" activado, mover el puntero sobre otro elemento con un menú contextual abierto ya no cambia la selección, por lo que Eliminar y los demás comandos del menú actúan sobre el elemento en el que hiciste clic con el botón derecho. (#935)
- En el tema oscuro, los menús y las listas desplegables ya no tienen un borde negro y una sombra dura, sino una sombra suave como la de los cuadros de diálogo, y cuando se establece un tinte de fondo, los menús, las listas desplegables, la información sobre herramientas y los cuadros de diálogo también adoptan el tinte (#798)
- Las ubicaciones de red ya no se enumeran dos veces, y una que quites sigue sin aparecer cuando vuelvas a visitarla, hasta que la escribas en la barra de direcciones. (#250)
- Al escribir una página del Panel de control tal como la muestra el Explorador de archivos (por ejemplo, `Control Panel\Hardware and Sound`), una carpeta `shell:` o un objeto `::{CLSID}` en la barra de direcciones, ahora se abre en el Explorador de archivos; si Windows no enumera una página allí, se indica que no se pudo encontrar, y las carpetas se siguen abriendo en Arke (#504)
- La barra lateral que se abre sobre la contraída ahora se cierra cuando el puntero sale de la ventana, en lugar de permanecer abierta. (#841)
- Una operación en espera en la cola ahora muestra su posición, por ejemplo, «En cola (2 de 5)». (#741)
- F2 cambia el nombre de un favorito, una unidad o una ubicación de red en la barra lateral, y también permite cambiar el nombre de un favorito en Inicio con la barra lateral contraída y Favoritos plegado. (#795)
- Con «Mostrar extensiones de archivo» desactivado, al cambiar el nombre de un archivo ahora solo se muestra su nombre sin la extensión, y esta se conserva, como en el Explorador de archivos. Al hacer clic en otro elemento mientras se cambia el nombre, la selección permanece en el elemento en el que se hizo clic; antes volvía al elemento cuyo nombre se estaba cambiando. (#663) (#874)
- En la vista Detalles y en la vista de columnas, arrastrar desde el espacio en blanco de una fila no seleccionada (después del nombre, entre columnas o junto al tamaño) ahora dibuja un rectángulo de selección, como en el Explorador de archivos; los elementos seleccionados se siguen moviendo o copiando al arrastrarlos desde cualquier parte de su fila, y cualquier elemento puede arrastrarse desde su icono o texto. (#917) (#871) (#973)
- Al hacer clic dentro de un texto en persa, árabe o hebreo en el cuadro de cambio de nombre, la ventana Propiedades y los cuadros de búsqueda y dirección, el punto de inserción ahora se coloca donde se hizo clic y se dibuja donde realmente está (#868)
- Los lectores de pantalla leen los nombres de archivo tal como los muestra la lista: sin la extensión mientras las extensiones estén ocultas. (#880)
- Cuando NVDA ya se está ejecutando al abrir una ventana de Arke, ahora sigue el foco del teclado en esa ventana desde el principio y lee cada elemento a medida que te desplazas por la lista de archivos o Quick Look. Antes, NVDA a veces examinaba la ventana un instante antes de que la compatibilidad de Arke con los lectores de pantalla estuviera lista y luego permanecía en silencio mientras el foco se movía con el teclado.
- Arrastrar el cuadro de búsqueda ahora mueve realmente la ventana, como el resto de la barra de título; en 0.11, la ventana se quedaba quieta.
- Al hacer clic en el cuadro de búsqueda vacío, ahora se comienza con el ámbito elegido en Configuración › Búsqueda, igual que con Ctrl+F; la opción pasa a llamarse «Ámbito de búsqueda predeterminado». (#896) (#833)
- La búsqueda en las subcarpetas y en todo el equipo no distingue entre mayúsculas y minúsculas, como el Explorador de archivos: «Heronite» ahora también encuentra heronite.zip
- Ctrl+Alt+Space añade el elemento bajo el cursor a la selección o lo quita de ella, como hace Ctrl+Space: úsalo donde Ctrl+Space activa y desactiva el método de entrada chino. (#944)
- Los accesos directos (archivos `.lnk` y `.url`) ahora muestran la pequeña flecha de acceso directo en el icono, como en el Explorador de archivos, en todos los tamaños de icono
- Al grabar un método abreviado como Ctrl+Shift+-, ahora se muestran y se anuncian las teclas presionadas en lugar del símbolo obtenido con Mayús (Ctrl+_), y los métodos abreviados guardados anteriormente se muestran de la misma manera (#883)
- En una pestaña dividida, el lado activo se distingue más fácilmente: además de su borde de color de énfasis, el fondo está ligeramente teñido con el color de énfasis
- El gesto de pinza en un panel táctil de precisión ahora cambia el tamaño de los iconos, como Ctrl+rueda. (#825)
- Una carpeta que eliminas o mueves en Arke ahora desaparece de inmediato del árbol de carpetas de la barra lateral, y las carpetas que otros programas crean o eliminan en la carpeta que estás viendo también se añaden a él o desaparecen; las demás carpetas del árbol se actualizan al volver a expandirlas. (#914)
- Los dígitos de la interfaz ahora tienen todos el mismo ancho, por lo que los nombres y los números como «202611» y «202622» se alinean como en el Explorador de archivos.
- El aviso «Movido a la Papelera de reciclaje» (y otros avisos) ahora siempre se cierra solo tras el tiempo habitual, incluso cuando eliminas varias veces seguidas; solo espera mientras el puntero está sobre él. (#887)
- Con las actualizaciones automáticas activadas, cuando se encuentra una actualización ahora se muestra en una única tarjeta que cambia en el mismo lugar («Se encontró 0.12.0, descargando en segundo plano 43%», luego «Reiniciar ahora»), en lugar de mostrar primero brevemente «disponible» con botones. Activar las actualizaciones automáticas busca actualizaciones de inmediato, una actualización descargada mientras Arke se ejecuta en segundo plano sin ninguna ventana abierta se instala al instante, de modo que la siguiente ventana ya muestra la nueva versión, una versión de prueba más reciente que la versión estable indica cuándo se realiza el cambio, y Configuración muestra cuándo buscó Arke por última vez. Además, al actualizar Arke ya no se te pide que actualices manualmente el servicio en segundo plano de búsqueda cada vez; Configuración solo ofrece la actualización cuando el servicio instalado es demasiado antiguo para funcionar con esta versión.
- Win+E sigue abriendo Arke mientras se ejecuta en segundo plano, en equipos donde Windows envía Win+E directamente al Explorador de archivos; antes, podía volver al Explorador de archivos después de un tiempo hasta que Arke se reiniciaba (#34)

## 0.11.2 (2026-12-04)

### Correcciones

- En la ventana Propiedades, Tab y Shift+Tab permiten desplazarse entre los controles, Space cambia el estado de las casillas Solo lectura y Oculto, y los lectores de pantalla las leen como casillas con su estado, incluido «algunos» (#795)
  
Cuando falla una operación de archivos mientras el foco del teclado está en la lista de archivos, como al eliminar un archivo que está en uso, el foco del teclado pasa al botón Reintentar o Cerrar del mensaje de error y los lectores de pantalla leen el mensaje; Esc vuelve a la lista y F6 permite llegar a un mensaje de error visible (#795)
- Los menús de Inicio, la barra lateral y las pestañas ahora tienen teclas de acceso, subrayadas como en el menú de la lista de archivos y anunciadas por los lectores de pantalla, y al pulsar una letra se ejecuta su elemento. El botón Abrir con de Quick Look también tiene una tecla, Ctrl+Shift+Enter, y los botones indican sus teclas. Tab en el panel Opciones de vista vuelve de la última opción a la primera (#795)
- Los lectores de pantalla pueden leer la tecla de método abreviado (como Alt+Enter) y la tecla de acceso de cada elemento del menú contextual, como en los menús del Explorador de archivos (#795)
- Los menús de las tarjetas de Inicio, las pestañas, las filas de la barra lateral y el historial Atrás y Adelante reciben el foco del teclado al abrirse: las teclas de dirección, Home, End, Enter y Esc funcionan en ellos, los lectores de pantalla leen cada elemento y el foco del teclado vuelve a donde estaba al cerrarse el menú (#795)
- Los lectores de pantalla ahora leen Quick Look (con el tipo y el tamaño del elemento) mientras está abierto, y la ventana Propiedades en cuanto se abre, en lugar de permanecer en silencio (#795)
- Lectores de pantalla y teclado: Enter sobre un elemento de la Papelera de reciclaje abre su menú (Restaurar, Abrir ubicación original, Eliminar permanentemente); la página que se muestra cuando no se puede abrir una carpeta coloca el foco del teclado en Reintentar o Iniciar sesión, con Tab y las flechas para moverse entre sus botones; al usar Iniciar sesión, el mensaje ya no se vuelve a leer por encima del cuadro de diálogo de inicio de sesión; si falla una restauración o una eliminación permanente en la Papelera de reciclaje, el foco del teclado se coloca en su mensaje (#795)
- El comando «leer barra de estado» de NVDA (NVDA+End) ahora lee el recuento de elementos y la selección de la carpeta actual (#795)
- Con Arke instalado para todos los usuarios y «Abrir carpetas en Arke» activado, los programas que se ejecutan como administrador (como «Abrir ubicación del archivo» del Administrador de tareas) abren las carpetas en Arke en lugar de fallar con «Clase no registrada»; Arke sigue ejecutándose con tu cuenta, no como administrador (#451)
- Los programas que se ejecutan como administrador (como «Abrir ubicación del archivo» del Administrador de tareas) ahora abren carpetas en Arke con cualquier copia de Arke, no solo con una instalación para todos los usuarios: al activar «Abrir carpetas en Arke» se pide aprobación de administrador una vez, y Arke sigue ejecutándose con tu cuenta. Si se rechaza, solo esos programas siguen usando el Explorador de archivos, y Configuración ofrece «Corregir» para volver a preguntar; al desactivar la opción, se elimina de nuevo (#451, #629)
- Después de usar «Grabar con el Explorador de archivos» en un disco en blanco, las ventanas que el Explorador de archivos abre en esa unidad mientras se graba permanecen en el Explorador de archivos en lugar de volver a abrirse en Arke (#470)
- Una carpeta sincronizada por un proveedor de servicios en la nube, como Synology Drive, conserva su propio nombre en los favoritos y en Este equipo, en lugar de mostrar el nombre del proveedor. (#801)
- «Mostrar en la carpeta» de otros programas ya no sigue fallando con «Clase no registrada» después de que se moviera o eliminara una copia de Arke que antes se iniciaba: con «Abrir carpetas en Arke» activado, Arke vuelve a crear en cada inicio el registro que utilizan (#750, #793)
- En el cuadro de diálogo «Algunos nombres ya están en uso», el foco del teclado comienza en Continuar, Tab llega a todos los botones, incluidos Conservar ambos, Reemplazar y Omitir de cada elemento, y Enter y Space los activan, para que los usuarios de lectores de pantalla puedan responder (#795)
- Inicio, la Papelera de reciclaje y Configuración en la barra lateral se abren como una carpeta: Ctrl+clic abre la página en una nueva pestaña en segundo plano, Ctrl+Shift+clic o Ctrl+clic central la abren en una nueva pestaña en primer plano, y Ctrl+clic ya no cierra Configuración si está abierta. (#591, #787)
- Se puede llegar a todos los controles del cuadro de diálogo de unidad de red y del cuadro de diálogo Áreas de trabajo con Tab: sus cuadros de texto son paradas de tabulación, Tab ya no se queda atascado en el nombre del área de trabajo, y cada fila de opciones (tipo de conexión, letra de unidad, método de inicio de sesión) constituye una única parada en la que las teclas de dirección eligen una opción. La confirmación de la Papelera de reciclaje recibe el foco del teclado al abrirse, por lo que Enter, Esc y Tab funcionan en ella de inmediato (#795)
- Con densidad compacta, la barra de uso de la última unidad de Este equipo en la barra lateral ya no se corta. (#673)
- Los iconos de carpeta personalizados de Favoritos se mantienen nítidos en la barra lateral mientras la página Inicio o Configuración está abierta. (#761)
- Ya se pueden volver a escribir espacios al cambiar el nombre de un favorito en la barra lateral (#807)
- Filtrar una carpeta en el cuadro de búsqueda no distingue entre mayúsculas y minúsculas: al escribir «Heronite» ahora se encuentra heronite#2.0.0.zip
- Los favoritos de la página Inicio muestran el icono personalizado de la carpeta, igual que en la barra lateral
- Cambiar nombre en el menú de un favorito de Inicio también funciona con la barra lateral contraída, y F2 sobre un favorito de Inicio permite cambiarle el nombre. Al contraer la barra lateral con Ctrl+B cuando el foco está en ella, este pasa a la carpeta en lugar de perderse (#795)
- Al escribir en el cuadro de búsqueda de Inicio ahora se cierran las opciones de búsqueda que aparecen debajo, como ocurre en una carpeta, en lugar de dejar que sigan tapando los resultados
- El foco ya no se queda en un elemento inexistente, donde Tab y los métodos abreviados dejan de funcionar y un lector de pantalla se queda en silencio: Esc en el menú de una fila de la barra lateral vuelve a la fila; Atrás y Adelante entre una carpeta e Inicio o la Papelera de reciclaje llevan el foco a lo que se muestra; un botón que se vuelve gris mientras trabaja (Corregir, Continuar en la solicitud de administrador) conserva el foco; Detener y Desbloquear en la ventana Propiedades lo dejan en la ventana; Atrás al primer paso de la guía de configuración lo sitúa en la guía. Si alguna otra cosa aún se lo quita, el foco pasa al lugar más cercano que sigue existiendo. Con la barra lateral contraída, Tab en Inicio y en la Papelera de reciclaje también llega al cuadro de búsqueda de la página (#795)
- A los botones de la parte inferior del menú contextual (Cortar, Copiar, Cambiar nombre, Eliminar) se puede llegar con las teclas de dirección, y los lectores de pantalla los leen: Abajo desde el último elemento lleva hasta ellos, Izquierda y Derecha permiten moverse entre ellos, y Entrar pulsa el botón correspondiente. Arriba desde el primer elemento sigue llevando a "Más opciones" (#795)
- Al hacer clic con el botón derecho fuera de un menú abierto, incluso justo al lado de su borde, ahora se cierra y se abre el menú de lo que hay bajo el puntero, como en el Explorador de archivos (#600)
- Cuando un menú del botón derecho tarda más de 5 segundos en leerse, el registro ahora indica en qué paso se ha atascado y qué extensiones intervienen. Si se abandona el menú de un tipo de elemento, este deja de leerse por adelantado, de modo que una extensión bloqueada tampoco retrasa el menú siguiente (#726)
- Los menús de Inicio, de la barra lateral y de las pestañas permanecen abiertos al pulsar Ctrl, Mayús o Alt por separado, como el menú de la lista de archivos, de modo que pulsar Ctrl para silenciar un lector de pantalla ya no los cierra (#795)
- F6 en Inicio y en la Papelera de reciclaje recorre únicamente lo que muestra la página, en lugar de dejar el foco en la vista de carpetas oculta, y los lectores de pantalla leen la carpeta seleccionada con las teclas de dirección en las sugerencias de la barra de rutas (#795)
- En la ventana Propiedades, el foco permanece en la fila SHA-256 mientras Calcular se convierte en Cancelar y después en Copiar, y Tab sigue funcionando después de que desaparece un botón como Desbloquear (#795)
- Con la barra lateral contraída, los favoritos muestran el icono personalizado de su carpeta, como en la barra lateral completa (#808)
- En la Papelera de reciclaje, la tecla Menú, Shift+Menu y Shift+F10 abren el menú del elemento que tiene el foco, y las teclas de dirección, Entrar y Esc funcionan en ese menú, que ahora leen los lectores de pantalla (#795)
- Al hacer clic con el botón derecho en cualquier parte de un cuadro de texto (búsqueda, cambio de nombre, barra de direcciones) se conserva el texto seleccionado, de modo que Cortar y Copiar del menú actúan sobre él, como en el Explorador de archivos (#693)
- Al arrastrar archivos con el botón derecho dentro de Arke o hacia el Explorador de archivos, al soltarlos se muestra el menú para elegir copiar, mover o crear un acceso directo, también en la carpeta en la que están y en una carpeta de otra pestaña (#667)
- El texto seleccionado en árabe o hebreo en los cuadros de búsqueda, cambio de nombre y direcciones ahora se resalta por completo, incluso con Seleccionar todo (#692)
- Cuando el cuadro de búsqueda tiene como ámbito Subcarpetas o Este equipo, el cuadro vacío ya no convierte la lista en unos resultados de búsqueda vacíos: la lista conserva los archivos de la carpeta hasta que se escribe, como en el Explorador de archivos, de modo que Tab pasa del cuadro a los archivos (#795)
- Tab en el cuadro de búsqueda pasa directamente a la lista de archivos, como en el Explorador de archivos, en lugar de detenerse en las opciones de búsqueda situadas debajo. Alt+Down, o Entrar en el cuadro vacío, las abre (#795)
- Mayús con la tecla Menú abre el menú contextual con los comandos adicionales que Windows muestra solo con Mayús, como Mayús+clic derecho (#795)
- Shift+F10 y la tecla Menú abren el menú de la fila de la barra lateral que tiene el foco, el mismo menú que abre su clic con el botón derecho (#795)
- Al mantener el puntero sobre el botón Maximizar se muestran los diseños de acoplamiento de Windows 11, y un doble clic en la barra de título maximiza o restaura la ventana a la primera, incluso justo después de que el puntero llegue a ella
- En una pestaña dividida, uno de los lados con la vista Columnas ya no muestra un panel de vista previa vacío junto a su propia columna de vista previa (#806)
- Al anular la división de una pestaña se conserva el lado actual y se cierra el otro, en lugar de convertirlo en una pestaña nueva, de modo que dividir y anular la división ya no acumula pestañas. Ctrl+Shift+T vuelve a abrir el lado cerrado como una pestaña. (#796)
- Quick Look reproduce los vídeos panorámicos de alta resolución (como una película de 3840x1608) ocupando toda la ventana, en lugar de mostrarlos pequeños en el centro con negro alrededor
- Al arrastrar un borde de la ventana siempre se cambia su tamaño; una pulsación en el borde ya no se transmite a lo que hay bajo el puntero (#658)
- En una carpeta de WSL, los cambios al eliminar (incluido Shift+Delete), mover, cambiar el nombre o crear elementos en Arke ahora se reflejan en la lista de inmediato, en lugar de tras una actualización manual. (#804)

## 0.11.1 (2026-12-03)

### Correcciones

- Con "Abrir carpetas en Arke" activado, al escribir en Win+R solo un servidor como `\\192.168.1.5`, este se abre en Arke y muestra sus recursos compartidos, en lugar de abrir el Explorador de archivos (#676)
- En la vista Iconos, las casillas de los elementos se dibujan encima de las miniaturas en lugar de quedar ocultas debajo (#746)
- En la vista Columnas, los elementos de la columna primaria se pueden arrastrar como cualquier otro elemento, y la columna se desplaza cuando un arrastre se acerca a su parte superior o inferior (#525)
- Los cuadros de diálogo de confirmación ahora funcionan con el teclado como los del Explorador de archivos: se abren con el foco en el botón de confirmación, Izquierda, Derecha y Tab permiten desplazarse entre los botones con un indicador de foco visible, y Espacio o Entrar pulsan el botón que tiene el foco, de modo que ir a Cancelar y pulsar Espacio ya no elimina (#564)
- Al arrastrar archivos sin mantener pulsada ninguna tecla, estos se mueven dentro de la misma unidad y se copian a otra, como en el Explorador de archivos; una opción de configuración puede hacer que siempre se copien
- Las barras de uso de las unidades de Inicio y de la barra lateral vuelven a usar el color de énfasis, de modo que un nuevo color de énfasis aparece en Inicio de inmediato; una unidad casi llena sigue poniéndose roja (#716)
- El menú que aparece después de arrastrar con el botón derecho muestra lo que otros programas añaden para la carpeta de destino, como "Extraer aquí" de 7-Zip (#719)
- Los archivos que se sueltan sobre un programa (.exe, .bat o .cmd, o un acceso directo) se abren con él, como en el Explorador de archivos (#458)
- Al continuar como administrador ya no se vuelve a preguntar por los mismos nombres ya existentes: se mantiene la elección anterior, como Reemplazar, siempre que los archivos no hayan cambiado (#586)
- Ahora se pregunta en la propia tarjeta de la operación por los elementos rechazados por falta de permisos (en Archivos de programa, por ejemplo): Continuar solicita permiso de administrador y los completa, Omitir los deja como están. En cambio, al cambiar el nombre o crear una carpeta, la pregunta aparece en un cuadro de diálogo. Si se responde que no en la solicitud del sistema, no cambia nada y Arke vuelve a preguntar (#586)
- Las carpetas arrastradas a Favoritos desde otro programa se comprueban al soltarlas, de modo que una carpeta temporal, como una arrastrada desde 7-Zip, ya no se ancla
- Un favorito arrastrado fuera de la barra lateral y soltado sobre una carpeta permanece en Favoritos en lugar de eliminarse
- Al ir Atrás o Subir, la carpeta de la que se viene permanece seleccionada y visible cuando los tamaños de carpeta están activados y la lista está ordenada por tamaño (#161)
- Una carpeta pegada sobre un vínculo a una carpeta del mismo nombre (una unión o un vínculo simbólico) se combina con ella, y solo se pregunta por los archivos del mismo nombre que hay dentro, en lugar de ofrecer únicamente Conservar ambos u Omitir (#713)
- Una pestaña ahora sigue a su carpeta cuando se cambia el nombre de esta, o de una superior, en Propiedades o en el Explorador de archivos, en lugar de quedarse en la ruta anterior con "ruta de acceso no encontrada" (#690)
- Un archivo de un recurso compartido cuya ruta supera los 260 caracteres se abre correctamente, y «Abrir con» muestra su extensión real, como en el Explorador de archivos (#712)
- Con monitores que usan escalas de pantalla diferentes, la ventana Propiedades se abre en el monitor de la ventana desde la que se abrió, con su tamaño habitual, y una ventana restaurada en otro monitor conserva el tamaño guardado (#466)
- «Más opciones» se abre más rápido y ya no falla si se vuelve a hacer clic con el botón derecho mientras aún se está cargando: un menú nuevo no se queda esperando detrás de uno ya cerrado, el proceso de menú en espera se prepara con los tipos de elementos en los que se hace clic con el botón derecho, y los submenús que tardan en cargarse, como «Abrir con», se cargan justo después del resto en lugar de retrasarlo (#726)
- Los accesos directos de red del Explorador de archivos aparecen en la barra lateral, y un acceso directo a una carpeta abre su destino en lugar de una carpeta que contiene target.lnk (#744)
- Los documentos de Word, Excel y PowerPoint muestran una miniatura en las vistas de iconos cuando Windows tiene una (la imagen que lleva el documento o una generada por la suite ofimática instalada), como en el Explorador de archivos
- Al abrir varios archivos seleccionados (con Abrir en el menú o con Entrar), se pasan a su programa de una sola vez, como hace el Explorador de archivos, de modo que tres vídeos se abren como una lista de reproducción en una sola ventana del reproductor en lugar de en tres ventanas (#747)
- Si se abre una carpeta o un archivo justo después de cambiarle el nombre, como al pulsar Entrar tras nombrar una carpeta nueva, se abre con el nuevo nombre en lugar de mostrar a veces el error «ruta de acceso no encontrada»
- La ventana Propiedades se adapta a la escala de la interfaz
- «Reabrir pestaña cerrada» está siempre en el menú de una pestaña, atenuada si no se ha cerrado ninguna, y también en el menú de ventana del espacio vacío de la barra de título (#668)
- Al arrastrar archivos con el botón derecho desde otro programa, como el Explorador de archivos, y soltarlos en Arke, aparece el menú para elegir entre copiar, mover o crear un acceso directo (#667)
- La tecla de «Buscar en este equipo», cuando no hay ninguna ventana abierta, coloca el cursor en el cuadro de búsqueda incluso cuando las ventanas nuevas se abren en Inicio, en lugar de que Inicio se abra encima de la búsqueda (#708)
- Cambiar entre versiones, como la versión final y una candidata para lanzamiento, ya no restablece la configuración, y se conservan las opciones que esta versión no reconoce
- Los iconos de programas, accesos directos y archivos de icono se ven nítidos en la vista de iconos, también en pantallas con escalado (#748)
- La búsqueda de métodos abreviados de teclado encuentra un comando por cualquiera de sus teclas, como «Pestaña siguiente» con Ctrl+PageDown, no solo por la primera
- «Mostrar en la carpeta» desde otro programa ahora trae al frente una ventana minimizada de Arke cuando la carpeta ya está abierta (#669)
- Inicio, en la parte superior de la barra lateral, y Configuración, en la inferior, se alinean con los títulos de sección y las pestañas, en lugar de quedar 4 píxeles más a la izquierda (#686)
- Las grabaciones de vídeo `.ts` (flujos de transporte MPEG) se tratan como vídeos: usan un fotograma como miniatura en el panel de vista previa y en Propiedades, y se reproducen en Quick Look. Los archivos de TypeScript con la misma extensión siguen mostrándose como código
- La opción de actualización automática ahora indica que Arke comprueba si hay actualizaciones aproximadamente una vez por hora, como realmente hace, no una vez al día
- Los lectores de pantalla leen el estado de actualización en Configuración › Acerca de, como «Arke está actualizado»: junto con el nombre de la tarjeta Actualizaciones, cuando cambia, y ahora el tabulador se detiene en ella (#322)
- La eliminación de un área de trabajo guardada se puede deshacer desde el aviso que aparece
- Arke ya no ejecuta wsl.exe para enumerar las distribuciones de WSL en la barra lateral, sino que las lee del Registro; algunos programas antivirus marcaban esa ejecución, que podía tardar segundos (#734)

## 0.11.0 (2026-12-01)

### Funciones nuevas

- Acrílico es un nuevo material de fondo en Windows 11: la barra lateral y la barra superior dejan ver el escritorio y las ventanas que hay detrás, difuminados. Se puede elegir en Configuración › Apariencia › Material de fondo
- Los archivos de música muestran la carátula que contienen como miniatura y en la vista previa; las canciones sin carátula conservan su icono (#449)
- Al registrar un método abreviado en Configuración, Retroceso ahora lo borra, de modo que un comando puede quedar sin tecla asignada; Restablecer restaura el valor predeterminado (#604)
- Al copiar o mover elementos a nombres que ya están en uso, ahora se pregunta en el cuadro de diálogo propio de Arke en lugar del de Windows: cada elemento aparece con ambos tamaños y fechas (el más reciente marcado), cada uno con sus propios botones Conservar ambos, Reemplazar u Omitir, además de botones para todos. Las carpetas con el mismo nombre se combinan y también se pregunta por los archivos que contienen; nunca se reemplaza nada que aparezca mientras tanto
- Cuando copiar, mover, eliminar, cambiar el nombre o crear una carpeta requiere permisos de administrador (en Archivos de programa o en la raíz de C:, por ejemplo), el aviso y el centro de operaciones ofrecen «Continuar como administrador»: Windows solicita el permiso y Arke se encarga del resto, con su propio indicador de progreso y la opción Cancelar, preguntando antes por cualquier nombre que ya esté en uso (#586, #575)
- Ctrl+clic con el botón central abre una carpeta en una pestaña nueva y cambia a ella (#591)
- Las carpetas a las que se asigna un icono personalizado en el Explorador de archivos (mediante su desktop.ini) también lo muestran en Arke, nítido en todos los tamaños: en iconos grandes, un icono de 256 px ocupa todo el mosaico como una carátula. Los mosaicos de favoritos de la barra lateral también lo muestran (#274)
- Configuración › Búsqueda define dónde busca Ctrl+F: esta carpeta, sus subcarpetas o este equipo (#513)
- Los archivos de Photoshop (PSD, PSB) e Illustrator (AI) muestran la miniatura guardada en su interior, en la vista de iconos y en la vista previa, sin ningún complemento de miniaturas instalado; un archivo guardado sin ella conserva su icono (#365)
- La ventana Propiedades de una unidad completa calcula su espacio al instante a partir del índice de búsqueda cuando el servicio de búsqueda sigue la unidad para «Buscar en este equipo»: las carpetas de compilación que el índice omite se cuentan mientras este se genera, por lo que ya no se recorren, y si alguna ha cambiado desde entonces, solo se recorre una vez
- Una tecla que trae Arke al frente desde cualquier programa con el cursor en «Buscar en este equipo»: se configura en Configuración › Métodos abreviados de teclado y no hay ninguna asignada de forma predeterminada (#293)
- La vista previa muestra la resolución, la duración y la velocidad de bits de un vídeo, y la duración y la velocidad de bits de un archivo de música, como los detalles del Explorador de archivos; Quick Look muestra la resolución y la duración junto al tamaño (#574)
- Los botones situados junto a la barra de direcciones ahora dependen solo del ancho de la ventana, no de la profundidad de la carpeta: la barra de direcciones mantiene su espacio en la fila y, si una ruta es demasiado larga, se contrae en «…» (haz clic en el extremo vacío de la barra para verla completa) (#528)
- Los nombres en chino se pueden encontrar por su pinyin completo o por sus iniciales: al escribir baogao o bg se encuentran 报告.docx y 報告.docx, en chino simplificado y tradicional, al filtrar una carpeta, buscar en subcarpetas y buscar en este equipo (#217)
- Modo portable: coloca un archivo llamado `portable` o una carpeta `data` junto a arke.exe y Arke guardará allí su configuración, índice, registro y miniaturas, y no escribirá nada más en Windows (#345)
- La Papelera de reciclaje tiene un cuadro de búsqueda en la barra de título: Ctrl+F filtra la papelera por nombre o por la carpeta desde la que se eliminó un elemento (#559)
- El texto en árabe, hebreo, persa y otros idiomas de derecha a izquierda se muestra en el orden correcto en los nombres de archivo, la barra de direcciones, las vistas previas y en todas partes, en lugar de aparecer invertido; los nombres largos se ajustan a dos líneas en la vista de iconos siguiendo el orden de lectura, y un nombre abreviado acaba con puntos suspensivos a la izquierda, donde se detiene la lectura (#277)
- Arrastrar el cuadro de búsqueda mueve la ventana, como el resto de la barra de título
- El cuadro de búsqueda ahora muestra los filtros definidos (tipo, tamaño, fecha) como tokens delante del texto, con el ámbito a su derecha, por lo que desaparece el chip azul de la barra de herramientas de la carpeta; Retroceso al principio del cuadro elimina el último token y, si el cuadro es estrecho, los muestra como un recuento
- El recuento de elementos y la selección (cuántos y su tamaño) ahora se muestran en una fina barra de estado bajo la lista, lo que deja más espacio para la ruta en la fila superior; se puede ocultar en Configuración › Archivos y carpetas (#528)
- Con Buscar en este PC activado, la búsqueda en las subcarpetas de una carpeta de una unidad local, incluido el contenido de los archivos, obtiene los resultados de su índice en lugar de recorrer todas las carpetas, por lo que la búsqueda en una carpeta grande termina mucho antes y los archivos en la nube que solo están en línea siguen sin descargarse; se sigue buscando en las carpetas que omite el índice, y los resultados de Buscar en este PC muestran los mismos atributos que la vista de carpeta (#563)
- Quick Look reproduce vídeos: empiezan a reproducirse con sonido, con reproducción y pausa (K), desplazamiento (← y → 5 segundos, o la barra), volumen y pantalla completa (F o doble clic; Esc para salir). Los controles se superponen a la imagen y se ocultan durante la reproducción. Los vídeos se descodifican en la tarjeta gráfica en un proceso independiente, de modo que un códec que falla o se bloquea nunca hace que Arke se cierre; un vídeo que no se puede reproducir en ese proceso muestra su primer fotograma y el botón Abrir, como antes (#37)
- Las miniaturas de vídeo en la vista de iconos llevan una pequeña marca de reproducción, para distinguir fácilmente los vídeos de las fotos (#481)

### Correcciones

- Lectores de pantalla: las unidades, carpetas y elementos recientes de Inicio ahora se anuncian como botones, no como vínculos (#322) Los desplegables cambian su valor con Up, Down, Home y End mientras están cerrados, como un cuadro combinado de Windows; Alt+Down o F4 abre la lista (#322) Tab pasa por el panel de búsqueda y por los botones de la fila del panel, de uno en uno; las teclas de dirección se mueven por su interior (#322)
- Al arrastrar archivos desde Bandizip con su función de arrastrar y soltar rápido activada, estos se extraen en la carpeta donde se sueltan, como en el Explorador de archivos (#553)
- Al abrir una unidad con un disco en blanco, ahora se indica que el disco está vacío y se ofrece grabarlo con el Explorador de archivos, en lugar de esperar muchos segundos para no mostrar nada (#470)
- Buscar una sola letra en este PC vuelve a ser más rápido: una consulta que coincide con casi todos los nombres ya no da primero un rodeo por los nombres únicos
- Las carpetas en la nube cuyo programa de sincronización solo añade archivos disponibles solo en línea cuando una ventana muestra la carpeta se cargan de forma más fiable al abrirlas, y al pulsar F5 en una de ellas se vuelven a pedir sus archivos al programa de sincronización (#319)
- El botón Vista previa ahora también activa y desactiva la columna de vista previa de la vista de columnas; al desactivarla, solo quedan las columnas de la carpeta superior y de la actual (#649)
- En el cuadro de diálogo de eliminación permanente, Y confirma y N cancela, como en el Explorador de archivos (#603)
- Configuración › Menú contextual asigna a cada entrada el mismo nombre que usa el propio menú, en todos los idiomas (#655)
- Copiar o mover elementos a una unidad que no puede conservar algunas de las propiedades de un archivo (una unidad USB exFAT) ya no produce errores: Arke pregunta, como el Explorador de archivos, si se deben copiar esos elementos sin ellas u omitirlos (#613)
- Ctrl+D mueve los elementos seleccionados a la Papelera de reciclaje, como en el Explorador de archivos
- Cuando se produce un error al eliminar muchos elementos, el mensaje ahora indica cuántos no se pudieron eliminar, el motivo más frecuente y nombres reconocibles, en lugar de una larga sucesión de nombres de archivo hash (#575)
- El botón de confirmación del cuadro de diálogo se muestra presionado mientras se mantiene pulsada la barra espaciadora sobre él (#564)
- El menú de una unidad de CD o DVD, o de una imagen de disco montada, ya no ofrece Formatear ni Liberador de espacio en disco, como en el Explorador de archivos
- Los archivos que se mantienen sobre la barra de rutas, Atrás o una carpeta de la barra lateral hasta que esta se abre ahora se pueden soltar en la zona en blanco de la carpeta abierta; antes, al soltarlos no ocurría nada (#596)
- Expulsar en una unidad de CD, DVD u óptica virtual ahora expulsa el disco o la imagen, como en el Explorador de archivos, en lugar de fallar con el mensaje "lo está usando" (#637, #643)
- Los archivos arrastrados desde el escritorio u otro programa ahora respetan las teclas que se mantienen pulsadas, como en el Explorador de archivos: Shift mueve, Ctrl copia, Ctrl+Shift crea accesos directos, y el cursor indica cuál (#609, #639)
- Cuando una operación falla en muchos elementos, el mensaje de error y el centro de operaciones pueden mostrar la lista completa de los elementos en los que se produjo un error, con el motivo de cada uno (#575)
- La Papelera de reciclaje rápida ya no se queda desactivada hasta que Arke se reinicia cuando la primera eliminación se realiza con la papelera vacía: esa eliminación pasa por Windows y la siguiente vuelve a ser rápida
- El encabezado Favoritos de la barra lateral ahora está sobre los iconos de favoritos, por lo que ya no parecen parte de Inicio, y al contraer Favoritos también se ocultan los iconos (#648)
- Abrir una carpeta con barras diagonales, como `arke /e/notes` desde Git Bash, ahora abre esa carpeta en Arke, en lugar de la ubicación predeterminada del Explorador de archivos (#550)
- Shelf puede ocultarse de la barra lateral como las demás secciones: haz clic con el botón derecho en su fila › Ocultar, y haz clic con el botón derecho en un espacio vacío de la barra lateral para volver a mostrarlo. Su contenido se conserva
- Inicio ya no muestra su bloque "Ubicaciones de red" cuando la sección Red está oculta en la barra lateral (#584)
- Inicio también tiene la barra de rutas: pulsa Ctrl+L o haz clic en ella, escribe o pega una ruta y pulsa Enter para ir a ella en la misma pestaña; Esc vuelve a Inicio (#479)
- Hacer clic en Inicio en la barra lateral mientras se muestra una pestaña de Inicio ya no cierra esa pestaña, por lo que "+" sigue añadiendo pestañas al final (#581)
- Inicio también tiene un cuadro de búsqueda: Ctrl+F busca allí en este PC en la misma pestaña, en lugar de saltar a la carpeta que hay bajo Inicio (#559)
- Las barras de uso de las unidades de Inicio son grises como las de la barra lateral y solo se vuelven rojas cuando una unidad está casi llena
- En idiomas con etiquetas largas, como el español, las etiquetas del panel Información ya no se superponen a sus valores (#597)
- La categoría de favoritos de la lista de accesos directos de la barra de tareas ahora se llama Favoritos, por lo que ya no comparte nombre con la categoría Anclados del propio Windows (#551)
- Al pegar miles de archivos cuando muchos de los nombres ya están en uso, solo se pregunta una vez y el proceso continúa hasta el final; si una copia en una pestaña en segundo plano hace una pregunta, esa pestaña pasa al primer plano en lugar de quedar esperando sin que se vea (#642)
- Las ventanas nuevas después de la primera ahora se abren centradas y con el tamaño de ventana recordado, en lugar del tamaño predeterminado (#583)
- Configuración › Acerca de › Licencias también enumera el material de terceros que no es código, como los datos de Unicode CLDR que lee la búsqueda de pinyin
- Rutas largas: se puede escribir o pegar un nombre de hasta 255 caracteres (si se pega uno más largo, se recorta para que quepa, como en el Explorador de archivos), y los elementos con rutas de más de 260 caracteres, en una unidad o un recurso compartido de red, se renombran, se devuelven a su sitio con Deshacer, se copian y se abren con sus nombres y extensiones reales, y una carpeta a esa profundidad se actualiza por sí sola cuando cambia su contenido (#645)
- Hacer clic con el botón derecho en el borde de un menú abierto ya no lo cierra (#600)
- Un menú contextual que se abre con el puntero sobre "Mostrar más opciones" ya no abre ese submenú automáticamente; este se abre cuando el puntero se mueve (#601)
- Al hacer clic con el botón central en Configuración, la Papelera de reciclaje o Inicio, se abre en una pestaña nueva detrás de la actual (#599)
- Al abrir una pestaña nueva, ya no aparecen fugazmente una barra lateral vacía y una página de Inicio vacía (#588)
- Las pestañas nuevas se abren como en un navegador: una pestaña nueva, Ctrl+T y las pestañas de la barra lateral van al final, y las carpetas abiertas en pestañas nuevas desde el contenido de una pestaña se colocan justo después de ella, en el orden en que las abriste (#656)
- La tarjeta de arrastre ya no se queda en pantalla tras soltar una carpeta donde no ocurre nada, como sobre sí misma (#578)
- Una carpeta de OneDrive ahora muestra las flechas de sincronización mientras aún está en curso la subida de un archivo que contiene, en lugar de una marca de verificación verde (#619)
- Las tarjetas de unidad muestran el espacio libre y la barra de uso de un disco en una unidad óptica, y una unidad vacía sigue apareciendo al instante (#647)
- "Abrir en Terminal" y "Duplicar pestaña" están en la paleta de comandos, por lo que se les puede asignar una tecla desde Configuración › Métodos abreviados de teclado (#632)
- Una lista larga de carpetas bajo una flecha de la barra de rutas ahora tiene una barra de desplazamiento (#558)
- La barra de rutas siempre se representa como un campo, igual que el cuadro de búsqueda, para distinguirse de los botones que tiene al lado (#646)
- Ctrl+W cierra la ventana Propiedades, igual que Esc (#566)
- El cuadro de diálogo de eliminación permanente abierto durante un cambio de nombre recibe las pulsaciones de Espacio y Entrar, en lugar de que Espacio abra Quick Look (#565)
- En el cuadro de diálogo de eliminación permanente, la tecla Espacio ahora confirma al soltarla, como un botón de Windows (#564)
- Una Papelera de reciclaje grande ya no se queda en "Cargando": los primeros elementos aparecen al instante y los demás lo hacen a medida que se leen (#660)
- Ahora se aprecia al actualizar (F5 o con el botón de actualizar): la lista vuelve a aparecer con un fundido una vez que se ha vuelto a leer la carpeta, como el breve destello del Explorador de archivos; con las animaciones desactivadas, el botón de actualizar se ilumina un instante en su lugar (#612)
- Ctrl+Shift+T vuelve a abrir una pestaña cerrada de Inicio, Configuración o Papelera de reciclaje como la página correspondiente, y el clic con el botón central en Inicio la abre en una pestaña nueva, igual que con Configuración (#599, #657, #660)
- Al seguir ejecutándose en la bandeja del sistema tras cerrarse la última ventana, Arke libera la memoria gráfica y los subprocesos de miniaturas inactivos que dejó esa ventana, por lo que consume menos memoria mientras no hay ninguna ventana abierta (#658)
- Las pestañas de Configuración y Papelera de reciclaje vuelven a su sitio al restaurar las últimas pestañas (#598)
- En los resultados de búsqueda, se puede cambiar el tamaño de la columna Ubicación arrastrando su borde, una ubicación larga conserva el principio y el final de su ruta, y una columna Modificado estrecha recorta la fecha en lugar de superponerla a la columna siguiente (#624, #625, #626)
- Mientras se muestran resultados de búsqueda en una pestaña, la pestaña, el título de la ventana y la barra de direcciones ahora muestran "Resultados de búsqueda en …" en lugar de seguir mostrando el nombre de la carpeta (#562)
- En la vista de doble panel, el separador también se puede arrastrar desde su lado derecho, en lugar de iniciar un cuadro de selección en el panel derecho (#567)
- En la vista dividida, la columna Tipo ahora aparece en los paneles con anchura suficiente, en lugar de omitirse siempre
- Las carpetas abiertas desde el menú Inicio (Documentos, Descargas y similares) ahora ponen Arke en primer plano, en lugar de limitarse a hacer parpadear su botón de la barra de tareas (#573)
- Las pestañas de la franja superior muestran la ruta completa de la carpeta al pasar el puntero por encima, como las pestañas de la barra lateral (#577)
- Arke anclado a la barra de tareas desde una de sus ventanas abre una ventana al hacer clic; mientras Arke permanecía en ejecución en segundo plano, el elemento anclado lo iniciaba en segundo plano y no aparecía nada. Los elementos anclados creados anteriormente, incluido uno de este tipo, se actualizan una sola vez y siguen compartiendo el botón de las ventanas de Arke (#589)
- Las miniaturas vistas anteriormente reaparecen más rápido: la caché de disco las guarda en unos pocos archivos grandes, en lugar de en decenas de miles de archivos pequeños, que el antivirus ya no analiza uno por uno. La carpeta de caché antigua se elimina una sola vez, por lo que las miniaturas se vuelven a crear a medida que se abren las carpetas
- En una pantalla táctil, arrastrar un dedo ahora desplaza la lista de archivos, que sigue deslizándose por inercia tras un gesto rápido, en lugar de dibujar un cuadro de selección; para mover archivos, mantén pulsado antes de arrastrar, como en el Explorador de archivos (#378)
- Escribir en la lista de archivos ahora también permite saltar a nombres chinos mediante su pinyin: `wd` o `wendang` selecciona 文档 (#659)
- Los botones, las etiquetas de teclas y los cuadros de texto tienen el mismo aspecto y responden igual en todas partes: un único conjunto de estilos de botón con un estado presionado y el anillo de foco de teclado, teclas mostradas como etiquetas de tecla en las opciones de vista, la paleta y Quick Look, y un mismo aspecto para los cuadros de texto
- Controles más ordenados: Copiar aquí, Mover aquí y Borrar son botones propiamente dichos con iconos en el estante, las teclas de método abreviado se muestran como simples etiquetas de tecla, las filas del menú contextual se reordenan con la misma fluidez que los favoritos, el campo de la ruta de descarga muestra la sugerencia completa y los segmentos seleccionados quedan redondeados dentro de su carril
- Barra lateral más fluida y uniforme: las pestañas y las tarjetas de favoritos de Inicio se arrastran como los mosaicos de favoritos (el elemento arrastrado deja su hueco vacío y se desliza hasta su nueva posición al soltarlo), el resaltado de la carpeta actual y de la pestaña activa se desplaza al nuevo elemento en lugar de saltar, la fila de Inicio se alinea con las pestañas y la barra de rutas que tiene al lado, y el matiz de fondo puede hacer que la barra lateral y la barra superior tengan el mismo color que la lista de archivos, blanco u oscuro (#576, #574)
- Sin el servicio de búsqueda, Buscar en este PC sigue encontrando, después de reiniciar Arke, los archivos añadidos mientras Arke estaba en ejecución, en lugar de encontrarlos solo cuando se reconstruye el índice
- Win+E con Arke minimizado ahora garantiza que la ventana pase al primer plano, en lugar de dejarla a veces detrás del otro programa (#573)
- Las ventanas abiertas en un segundo monitor con otra escala de pantalla, como Propiedades, conservan el tamaño asignado en lugar de escalarse dos veces (#466)
- Los archivos de WSL se pueden copiar a una unidad de Windows, incluidos los que tienen nombres que terminan en punto o espacio; los enlaces de Linux y otros archivos especiales, que Windows no puede leer, se marcan como fallidos en lugar de bloquear la copia (#594)
- Los archivos copiados dentro de una carpeta zip en el Explorador de archivos ahora se pueden pegar en Arke

## 0.10.3 (2026-11-29)

### Correcciones

- Un favorito soltado sobre la franja de pestañas vuelve a su sitio en lugar de eliminarse (#548)
- Los archivos arrastrados desde el Explorador de archivos hasta el borde de un favorito ahora se mueven a su interior en lugar de no hacer nada (#556)
- Activar "Abrir carpetas en Arke" ya no crea temporalmente una entrada del Registro que algunos programas antivirus señalan como un ataque (#540)
- Las vistas previas de Markdown ya no muestran etiquetas HTML como texto: las imágenes muestran su descripción, las etiquetas contenedoras se ocultan y el texto largo de una columna de tabla centrada se ajusta en líneas en lugar de invadir la columna siguiente (#547)
- Propiedades inicia el recuento de una carpeta o unidad en cuanto lee el elemento, en lugar de esperar a la imagen y al nombre del programa, de modo que el tamaño aparece antes y la ventana sigue respondiendo
- Propiedades de una unidad ahora cuenta en paralelo las carpetas que omite el índice de búsqueda (carpetas de compilación) y muestra el aumento de los totales, en lugar de parecer bloqueada
- Los lectores de pantalla pueden acceder a más partes de Arke: cada versión de la página Novedades indica si está expandida y permite leer sus notas, la guía de configuración recibe el foco al abrirse (Tab se mantiene dentro, Esc la cierra y el foco regresa), y los menús Ordenar y Opciones de vista se abren desde el teclado en la opción marcada, con las teclas de dirección para desplazarse, Entrar o Espacio para elegir y Esc para cerrar (#322)
- Un submenú del menú contextual ahora se cierra cuando el puntero se posa sobre los botones de icono situados debajo de las filas (#549)

## 0.10.2 (2026-11-28)

### Correcciones

- En la vista de columnas, la primera columna en la raíz de una unidad ahora enumera las unidades del equipo en lugar de permanecer vacía (#523)
- En la vista de columnas, la columna del nivel superior ahora se actualiza cuando se copian o mueven archivos a ella o se modifican en otro lugar, y F5 la actualiza (#524, #430)
- La lista de atajos ahora denomina "Buscar en subcarpetas" a Ctrl+Shift+F, para que pueda encontrarse por lo que hace (#514)
- Al iniciar sesión en una dirección WebDAV o SFTP escrita sin nombre de usuario, ahora se abre la carpeta en lugar de volver a pedir que se inicie sesión
- El borde de la barra lateral y los demás divisores se iluminan cuando el puntero está en cualquier punto sobre ellos y dejan de arrastrarse al soltar el botón en cualquier lugar
- Inicio ya no muestra las tarjetas de Favoritos cuando la sección Favoritos está oculta en la barra lateral (#539)
- Abrir una nueva pestaña Inicio ya no convierte la pestaña Inicio actual en la carpeta del usuario; varias pestañas pueden mostrar Inicio al mismo tiempo (#530)
- Los botones de icono de la parte inferior del menú contextual ya no muestran una letra como "(N)" después de sus nombres en chino y japonés; mientras se muestran las teclas de acceso, la letra aparece en pequeño junto al icono del botón (#422)
- Las carpetas de algunas unidades de red (NAS) ya no se recargan una y otra vez, lo que hacía parpadear la barra de direcciones (#536)
- Los archivos abiertos desde Arke ahora aparecen en los elementos recientes de Windows y en la lista de accesos directos de la barra de tareas de la aplicación con la que se abren, como ocurre con el Explorador de archivos (#532)
- Las herramientas de vista de la fila del panel también ceden espacio a la barra de rutas: cuando la fila se estrecha, el selector de vistas se reduce al botón de opciones de vista; después, Ordenar se traslada a "⋯" (con la columna y la dirección actuales marcadas), se omite el recuento de elementos y, en la vista dividida, la exploración sincronizada y la comparación se trasladan a "⋯" (marcadas mientras están activadas), todo ello antes de que lo hagan los botones de la selección y mucho antes de que la barra de rutas pierda un nivel (#474, #528)
- La unidad ya no parpadea en la barra de rutas mientras sus niveles se contraen en "…" a medida que el panel se estrecha (#538)
- Copiar o cortar archivos desde un teléfono u otra ubicación remota ya no descarga todo el contenido primero: al pegarlos, se transmiten mostrando el progreso y sin límite de tamaño, también al pegarlos en el Explorador de archivos. Las copias temporales que queden se eliminan (#529)
- Cuando la fila del panel se estrecha, el resumen de la selección se acorta primero; después, sus botones se trasladan a "⋯" de uno en uno, empezando por el menos usado, en lugar de todos a la vez; la barra de rutas conserva sus niveles hasta que solo queda "⋯" (#528, #388)
- Con muchas pestañas en la parte superior, las pestañas ya no se estrechan hasta reducir sus títulos a una o dos letras: al alcanzar una anchura mínima legible, las pestañas se desplazan, con botones de flecha en ambos extremos de la franja, y las pestañas inactivas ya no reservan espacio vacío para un botón de cierre oculto (#533, #541)
- Las actualizaciones automáticas ahora buscan una nueva versión aproximadamente una vez cada hora en lugar de una vez al día, por lo que una versión publicada después de otra el mismo día aparece en un plazo máximo de una hora

## 0.10.1 (2026-11-27)

### Correcciones

- Con la apertura mediante un solo clic, Alt+clic (o Alt+doble clic) abre las Propiedades del elemento, como en el Explorador de archivos (#493)
- Atrás y Adelante ahora también permiten pasar por Inicio y por la Papelera de reciclaje, como por cualquier carpeta (#490)
- Una carpeta en la nube (como WPS Cloud), cuyo programa de sincronización la rellena unos segundos después de abrirla, ahora muestra los archivos a medida que llegan, en lugar de permanecer vacía hasta que se sale de ella y se vuelve a entrar (#319)
- Mientras esté abierta la pregunta sobre el conflicto de nombres, la notificación ya no indica que se ha terminado de mover o copiar, y el recuento final refleja tus decisiones
- Las tarjetas de favoritos ahora pertenecen a Favoritos: ocultar Inicio ya no las oculta, y ocultar Favoritos oculta las tarjetas junto con la lista. Si ocultaste Inicio solo para quitar las tarjetas, oculta Favoritos en su lugar (#463)
- "Carpetas: antes que los archivos" vuelve a colocar las carpetas después de los archivos al ordenar en sentido descendente, como el Explorador de archivos. La nueva opción "Siempre al principio" las mantiene al principio en ambos sentidos; si preferías el comportamiento de 0.10, elígela en Configuración (#499, #435, #386)
- Los menús más altos que la pantalla ahora caben en ella y se desplazan, para que se pueda llegar a todos los elementos; los botones Cortar, Copiar, Cambiar nombre y Eliminar permanecen visibles, e Inicio y Fin llevan al primer y al último elemento
- Los botones Atrás y Adelante del ratón ahora se activan al soltarlos, como en el Explorador de archivos y los navegadores, en vez de al pulsarlos (#497)
- La ventana Propiedades se abre en el mismo monitor que la ventana desde la que se abrió (#466)
- Mantener pulsada la tecla Shift y hacer clic en Eliminar elimina permanentemente tras pedir confirmación, y Space confirma el cuadro de diálogo "¿Eliminar permanentemente?", ambos comportamientos como en el Explorador de archivos (#517, #422)

## 0.10.0 (2026-11-27)

### Funciones nuevas

- Al comprimir varios elementos, el archivo comprimido recibe el nombre de su carpeta, y el nuevo archivo queda seleccionado y listo para cambiarle el nombre (#409)
- Las copias y los movimientos, y Space, pueden enviarse a cualquier programa que indiques en Configuración (un programa de copia externo y un programa de vista previa, cada uno con una línea de comandos con marcadores como `{sources}`, `{dest}` y `{file}`). Sustituyen a las opciones de TeraCopy y QuickLook, que se convierten automáticamente. "Abrir con" ya no incluye VS Code, Zed y Cursor por su cuenta; añade ahí cualquier programa tú mismo
- Al seleccionar varios archivos comprimidos y elegir Extraer, cada uno se extrae en su propia carpeta, y una extracción o compresión iniciada mientras otra está en curso espera su turno en el centro de operaciones (donde se puede cancelar) en lugar de rechazarse; los ZIP con muchos archivos se extraen más rápido en SSD (#407)
- El menú contextual tiene teclas de acceso: pulsa la letra subrayada de un elemento para seleccionarlo, y los elementos que comparten una letra se turnan (#422)
- Al hacer doble clic en la Ubicación de un resultado de búsqueda se abre su carpeta con el elemento seleccionado; hacer doble clic en cualquier otro lugar de la fila sigue abriendo el elemento (#398)
- Los resultados de búsqueda se pueden seleccionar varios a la vez como los elementos de una carpeta, con Ctrl+A, Ctrl o Shift+clic, las teclas Shift+flecha o arrastrando un cuadro, y copiar, cortar, eliminar, arrastrar, el menú contextual y "Añadir al estante" se aplican a todos los resultados seleccionados, incluso de carpetas diferentes (#413)
- Al hacer clic con el botón derecho en el encabezado de una sección de la barra lateral se abre el menú desde el que se elige qué secciones se muestran, de modo que una sección oculta puede volver a mostrarse incluso cuando la barra lateral no tiene espacio vacío (#465)
- Configuración tiene un cuadro de búsqueda: escribe para encontrar un ajuste en cualquier página, en tu idioma o en inglés, y selecciónalo para ir a él (Ctrl+F) (#400)
- Una guía de configuración en el primer inicio: elige el gestor de archivos que usabas antes (Explorador de archivos, Total/Double Commander, Directory Opus/XYplorer o Finder) para configurar Arke de la misma forma, elige el aspecto, decide si Arke abre tus carpetas e importa tus elementos anclados de Acceso rápido. Se puede volver a abrir desde Configuración › Acerca de y desde la paleta de comandos
- Las instalaciones nuevas ya no expanden el árbol de la barra lateral para seguir la carpeta actual; el menú del clic derecho en un espacio vacío de la barra lateral incluye "Expandir hasta la carpeta abierta" para activarlo o desactivarlo (#416)
- La lista de lugares de la barra lateral tiene la misma barra de desplazamiento que la lista de pestañas cuando no cabe, por lo que se puede arrastrar o hacer clic en ella para desplazarla con precisión (#427)
- Tab y Shift+Tab recorren las listas de archivos, la barra lateral, la barra de rutas, los botones de la barra de herramientas y el cuadro de búsqueda, de modo que el otro panel de una vista dividida queda a una pulsación de Tab (#322)

### Correcciones

- Cuando otro programa inicia Arke como administrador, ahora se vuelve a abrir como el usuario en lugar de permanecer con privilegios elevados
- Los botones Atrás y Adelante ahora indican el nombre de la carpeta a la que llevan, y las pestañas de la barra lateral muestran la ruta completa de su carpeta al pasar el puntero por encima
- Los caracteres chinos, japoneses y coreanos adoptan las formas del idioma de la interfaz: Windows elige la fuente de reserva correspondiente en lugar de una lista fija
- Las carpetas en la nube, como WPS Cloud, muestran sus archivos solo en línea en cuanto las abres, y los archivos sincronizados ya no muestran una marca roja de "no sincronizado" (#319)
- En la vista de columnas, al arrastrar elementos a una carpeta o al espacio vacío de la columna primaria ahora se mueven o copian allí, y mantener un arrastre sobre el "…" de la barra de rutas muestra sus niveles como destinos de colocación (#430)
- La densidad de la lista compacta ahora es tan ajustada como la de la vista compacta del Explorador de archivos, y las carpetas, los lugares y las pestañas de la barra lateral también se ajustan a ella (#438)
- La búsqueda dentro de los archivos (`content:`) es más rápida
- Ctrl+F en el cuadro de búsqueda vuelve a buscar en esta carpeta después de Ctrl+K o Ctrl+Shift+F (#388)
- Ctrl+Shift+V ahora pega en la barra de direcciones, el cuadro de búsqueda, el cuadro de cambio de nombre y otros cuadros de texto, como Ctrl+V (#428)
- En la vista Detalles, el encabezado y las filas ahora se mantienen alineados al desplazarse horizontalmente, incluso después de rebasar el final o cuando las columnas vuelven a caber, y las barras de desplazamiento se dibujan por completo cuando la opción "Mostrar siempre las barras de desplazamiento" de Windows está activada (siempre en Windows 10) (#454)
- Hacer clic rápidamente varias veces ya no abre un elemento con cada clic después de un doble clic (#425)
- El arrastre de un archivo ahora comienza tras recorrer la misma distancia que en el Explorador de archivos (la configuración de arrastre del sistema, normalmente 4 px), de modo que un clic con un ligero temblor ya no lo mueve por accidente
- También se puede acceder al programa de vista previa externo a través de una canalización con nombre, de modo que un programa que ya se está ejecutando abre las vistas previas al instante; una línea de comandos después de `||` lo inicia cuando no se está ejecutando. La configuración de QuickLook de 0.9 se convierte para usar esto
- Al entrar en la barra lateral con F6, se llega a la fila de la carpeta actual, o a la carpeta más cercana por encima, sin abrir el árbol (#416)
- Con las carpetas antes que los archivos, las carpetas ahora permanecen al principio también en orden descendente (#435, #386)
- Las tarjetas de Inicio se abren con un doble clic, o con un solo clic si "Un solo clic para abrir" está activado, como los archivos recientes (#426)
- Inicio funciona con el teclado: Tab muestra un anillo de foco en una tarjeta, las teclas de flecha permiten moverse entre las tarjetas, Enter abre una y Shift+F10 abre su menú, y los lectores de pantalla leen la tarjeta bajo el anillo (#322)
- Tab ya no se queda atascado en la página de Inicio: recorre las secciones de la página, después pasa a otras partes de la ventana, y Tab en la página de la Papelera de reciclaje también avanza (#322)
- El índice de búsqueda de todo el equipo se reconstruye una vez tras actualizar (los resultados indican que pueden estar incompletos hasta que termine); ahora ocupa aproximadamente una quinta parte menos de memoria, y la primera búsqueda después de iniciar Arke espera menos al disco
- En el tema claro, los menús, la información sobre herramientas, los cuadros de diálogo, los controles desplegables y las notas pierden el contorno dibujado: una suave sombra justo en el borde los distingue en su lugar, por lo que parecen elevados en vez de contorneados (#403)
- La lista de archivos empieza un poco más separada de la barra lateral y el resaltado de una fila deja un pequeño espacio hasta la siguiente, como en el Explorador de archivos, de modo que una selección rectangular iniciada junto a la barra lateral ya no atrapa un archivo (#448)
- En el menú contextual, Abrir en Terminal se selecciona con T, como en el Explorador de archivos, y Shift con la letra de Eliminar elimina permanentemente tras pedir confirmación, como Shift+Delete (#422)
- Las entradas de extensiones del menú contextual que solo aparecen con los indicadores de menú del Explorador de archivos, como las de FastCopy, ahora se muestran (#439)
- Nueva pestaña ahora es un "+" en el encabezado Pestañas de la barra lateral, lo que deja su fila a las pestañas (#301)
- El centro de operaciones está más ordenado: su encabezado se alinea con la lista y siempre ofrece Pausar cola y Borrar finalizados, una línea separa cada operación, los iconos y los botones se centran en su operación, y se acorta un nombre de archivo largo en lugar del recuento de elementos; la nota de progreso de la parte inferior mantiene su texto en una sola línea; los cuadros de diálogo, los controles flotantes, las notas y las vistas previas de arrastre tienen una sombra más suave y natural (#403)
- Arke ya no se cierra justo después de iniciarse en instalaciones de Windows en las que se han eliminado algunos componentes del sistema (como la API de archivos en la nube); esas características simplemente se desactivan (#462)
- Las imágenes vuelven a abrirse en el Visor de fotos de Windows en lugar de quedarse en Cargando (#412)
- La vista previa y los detalles siguen a un archivo al volver a guardarlo, tanto si el programa escribe en él como si lo reemplaza (#434)
- El panel de vista previa y Quick Look muestran más rápido los archivos de texto y de registro grandes: solo se maquetan las líneas que se ven en pantalla y, al desplazarse más allá de los primeros 64 KB, se continúa por el resto del archivo
- La eliminación permanente de muchos archivos (Shift+Delete, vaciar la Papelera de reciclaje) es más rápida
- Las unidades USB, las tarjetas SD y los discos RAM ahora muestran miniaturas y tamaños de carpeta como las unidades internas
- La sugerencia del cuadro de búsqueda ahora siempre empieza por "Buscar", sea cual sea el ámbito elegido: la carpeta, sus subcarpetas o Este PC (#388)
- Con elementos seleccionados, la fila del panel agrupa sus botones en "⋯" antes de que compriman la barra de rutas, para que las carpetas superiores sigan al alcance (#388)
- Los iconos de archivo de Windows se dibujan al tamaño mostrado, por lo que las líneas finas ya no se cortan en el borde izquierdo (#455)
- Al seguir la carpeta actual en la barra lateral, solo se abre el árbol de Este PC: la fila de un favorito permanece como estaba, un favorito que coincide con la carpeta actual pasa a ser la fila seleccionada, y un favorito y la misma carpeta en Este PC se abren y se cierran de forma independiente; la barra lateral se desplaza hasta la fila de la carpeta en ese árbol, incluso si está dentro de un favorito (#424)
- La línea entre las ubicaciones y las pestañas de la barra lateral ahora sube hasta colocarse bajo las ubicaciones cuando estas ocupan menos espacio (una sección contraída, Red oculta), en lugar de dejar un espacio vacío (#453)
- En el modo "Abrir elementos con un solo clic", cada clic ahora abre el elemento, por lo que los clics rápidos permiten bajar varios niveles de carpetas, como en el Explorador de archivos (#425)
- Configuración › Acerca de tiene un botón "Destacar Arke en GitHub" y Novedades termina con una breve línea al respecto; ambos solo abren la página de GitHub de Arke. Novedades también se puede usar con el teclado: Tab y Shift+Tab permiten desplazarse por las versiones y los vínculos, y Space y Enter los activan
- Las carpetas de red (`\\server\share`, unidades de red asignadas) que se abren desde otros programas ahora van directamente a Arke, sin que antes aparezca la ventana del Explorador de archivos; si Arke no puede abrir alguna, esta vuelve al Explorador de archivos (#285)
- El área de contenido se sitúa más cerca de los bordes de la ventana, como la página en Edge, con esquinas más pequeñas; la densidad de lista Compacta la acerca aún más y Cómoda mantiene el espaciado anterior (#429)
- La columna Tipo usa los nombres que Windows asigna a los tipos de archivo, por lo que se lee y se ordena como en el Explorador de archivos y muestra los nombres que se hayan personalizado
- Al arrastrar un vínculo desde la barra de direcciones de un navegador, u otros archivos virtuales, a una carpeta de otra unidad, se crea el archivo en lugar de producirse un error de modo de subproceso (#461)
- Una unidad USB o un disco externo aparece una sola vez en Este PC y ya no vuelve a aparecer como dispositivo portátil (#437)
- Un archivo arrastrado desde una carpeta ZIP o desde otro programa ya no muestra su tamaño como un número de elementos mientras se prepara, y termina como un elemento en lugar de dos (#456)
- Copiar o pegar archivos grandes desde programas de control remoto como NetEase UU Remote ya no se queda atascado mientras se preparan los elementos, y Cancelar ahora detiene una copia de este tipo de inmediato (#456)
- En Windows 10, la ventana vuelve a tener su borde superior (#420)

## 0.9.2 (2026-11-25)

### Correcciones

- Las carpetas de unidades en la nube cuya aplicación de sincronización no agrega los archivos solo en línea hasta que se abre la carpeta en el Explorador de archivos (como WPS Cloud) ahora muestran esos archivos también en Arke, sin necesidad de abrir antes la carpeta en el Explorador de archivos (#319)
- Con "Abrir carpetas en Arke" activado, las carpetas que se abren desde otros programas llegan directamente al Arke en ejecución en lugar de volver a iniciarlo, por lo que "Abrir ubicación del archivo" también funciona en programas que impiden iniciar otros programas, como WPS Office (#340)
- La sección Red de la barra lateral se puede ocultar, como Favoritos y Este PC: basta con hacer clic con el botón derecho en su encabezado y, para volver a mostrarla, hacer clic con el botón derecho en el espacio vacío de la barra lateral. Las unidades de red asignadas se muestran entonces en Este PC, como en el Explorador de archivos (#387)
- La nota de progreso de la parte inferior muestra unas tijeras al mover archivos, como el centro de operaciones, en lugar del icono de copia (#403)
- Las carpetas a las que se accede mediante un punto de unión, como `current` de Scoop, se abren en una instancia de Arke iniciada por el instalador después de instalar o actualizar, y en los terminales que esta abre, en lugar de fallar con el error 448. Los archivos cuya aplicación se instaló con Scoop se abren en esa aplicación en lugar de preguntar qué aplicación usar (#406, #392)
- Al buscar en subcarpetas o en Este PC, solo se enumeran los nombres que contienen el texto tal como se escribió; los nombres que simplemente comparten algunas letras quedan bajo una fila contraída "Resultados similares" y se muestran de inmediato cuando no hay ninguna coincidencia exacta. Para obtener solo coincidencias exactas, empiece por `'` (#396)
- La línea entre las ubicaciones y las pestañas de la barra lateral siempre está visible, para que se pueda encontrar y arrastrar; al hacer clic en ella sin arrastrar, ya no se fija la altura de las ubicaciones
- Con "Abrir carpetas en Arke" activado, una carpeta que otro programa abre con `explorer.exe <folder>` (o `/select,` para un archivo, o la Papelera de reciclaje) se abre en Arke sin que antes aparezca la ventana del Explorador de archivos (#285)
- Al seleccionar texto arrastrando en un campo de texto, la selección sigue ampliándose cuando el puntero sale del campo (#410)

## 0.9.1 (2026-11-25)

### Correcciones

- En el tema oscuro, los iconos oscuros que Windows asigna a los elementos de menú bajo "Mostrar más opciones" (como Compartir) se dibujan con el color del texto para que puedan verse (#394)
- Un vínculo cuyo destino contiene caracteres que no son válidos en Unicode muestra ese destino y lleva hasta él, en lugar de mostrar una ruta con caracteres corruptos que no existe
- Arke se inicia cuando se le pide que abra una carpeta cuyo nombre está permitido por Windows pero no es Unicode válido, en lugar de cerrarse de inmediato
- Cuando se quita una unidad mientras una pestaña muestra la Papelera de reciclaje, ningún elemento de esa unidad sigue ya a la pestaña hasta la carpeta del usuario
- Eliminar elementos enviándolos a una Papelera de reciclaje con muchos elementos ya no tarda decenas de segundos y, cuando la papelera está llena, los elementos más antiguos hacen sitio, como en el Explorador de archivos (#379)
- Los lectores de pantalla como NVDA pueden leer Arke: la lista de archivos, la barra lateral, la barra de direcciones, Configuración y el menú contextual se anuncian a medida que se desplaza el foco, en lugar de no anunciar nada (#322)
- Al hacer clic dentro del cuadro de búsqueda mientras se escribe en él, el punto de inserción se coloca en ese lugar, en lugar de seleccionar todo el texto (#390)
- Configuración se puede usar con el teclado: Tab y Shift+Tab recorren los controles con un anillo que indica la posición, Space y Enter los activan, las flechas seleccionan un icono de tema, de color de acento o de tinte y mueven el control deslizante de opacidad, Up y Down cambian de categoría y F6 alterna entre las categorías y la página (#322)
- La configuración, los espacios de trabajo guardados, el estante, las vistas de carpeta y el historial de búsqueda se escriben en el disco antes de sustituir el archivo anterior, por lo que un corte de luz justo después de un cambio ya no puede dejarlos vacíos
- El lector de pantalla lee cada carpeta del árbol de la barra lateral con su profundidad real, en lugar de «nivel 1», y ya no dice «no seleccionado» en una de cada dos filas (#322)
- Los lanzadores y scripts pueden consultar el `state` de Arke sin los elementos seleccionados (`"selection": false`), de modo que las herramientas que solo necesitan las carpetas abiertas siguen siendo rápidas cuando hay miles de archivos seleccionados
- Los mensajes de error largos ya no se cortan: cuando el texto no cabe junto a sus botones, estos se colocan debajo y el mensaje ocupa todo el ancho de la notificación
- Los botones de la barra de herramientas se pueden usar con el teclado: F6 ahora se detiene en la barra de herramientas después de la barra de ruta de acceso, Left y Right desplazan el foco entre sus botones con un anillo que indica la posición, Space y Enter los activan y Esc vuelve a la lista de archivos; los lectores de pantalla anuncian el botón que tiene el foco (#322)

## 0.9.0 (2026-11-24)

### Funciones nuevas

- Ctrl+N abre una ventana nueva en la carpeta actual (#314)
- La ordenación funciona como en el Explorador de archivos: con las carpetas primero, una ordenación descendente (por nombre, fecha, tamaño, etc.) coloca las carpetas después de los archivos, de modo que los archivos más recientes aparecen primero al ordenar por fecha; al ordenar por tipo, las carpetas siguen apareciendo primero (#177)
- La carpeta Descargas se abre ordenada por Fecha de modificación, con los más recientes primero, como en el Explorador de archivos, hasta que se elige otra ordenación en ella (#248)
- Al agrupar por fecha, las carpetas van a la sección correspondiente a su fecha, como los archivos: después de estos cuando los más recientes aparecen primero y antes cuando aparecen primero los más antiguos, como en el Explorador de archivos (#286)
- Las pestañas ancladas vuelven a aparecer la próxima vez que se inicia Arke, sea cual sea el valor de «Abrir nuevas ventanas en» (#298)
- Al cambiar un nombre, Tab lo guarda y pasa a cambiar el del elemento siguiente, y Shift+Tab el del anterior (#310)
- La barra lateral es accesible para los lectores de pantalla y desde el teclado: F6 (Shift+F6 para retroceder) permite desplazarse entre la lista de archivos, la barra lateral, la barra de ruta de acceso y el cuadro de búsqueda; en la barra lateral, las teclas de dirección permiten desplazarse entre las filas, Right y Left las expanden y contraen, y Enter abre. Los lectores de pantalla pueden abrir y expandir las filas de la barra lateral aunque el desplazamiento las haya dejado fuera de la vista (#322)
- Los archivos zip y 7z creados con 7-Zip, WinRAR, Bandizip y otros se extraen incluso cuando usan un método de compresión distinto del habitual: Deflate64, BZip2, LZMA, XZ, zstd y PPMd en zip, y BZip2 y Deflate en 7z. Si uno está comprimido de una forma que Arke todavía no puede leer, se ofrece abrirlo con la aplicación predeterminada (#341)
- Al extraer un archivo zip o 7z protegido con contraseña, se solicita la contraseña y se vuelve a solicitar si es incorrecta; se admiten ZipCrypto y AES (#346)
- `arke.exe --search <text>` abre una ventana que busca el texto en todo el equipo (#188)
- Copiar muchos archivos pequeños entre SSD locales es mucho más rápido: Arke copia varios a la vez en lugar de delegar cada uno en Windows. La opción Copia rápida de la configuración lo desactiva
- Los grupos se pueden contraer y expandir con el cheurón de su encabezado (o con un doble clic); el teclado, Seleccionar todo y las selecciones de intervalos con Shift omiten los elementos contraídos (#287)
- Inicio, Favoritos y Este equipo se pueden ocultar de la barra lateral: haz clic con el botón derecho en el título › Ocultar, y haz clic con el botón derecho en un espacio vacío de la barra lateral para volver a mostrarlos; las pestañas aprovechan ese espacio, también en la barra lateral contraída (#323)
- Las carpetas cuyo nombre procede de su desktop.ini, como Desktop, Documents y Downloads en tu carpeta de usuario en un Windows que no esté en inglés, muestran ese nombre como en el Explorador de archivos, incluso cuando un programa antiguo escribió el desktop.ini en la codificación heredada de tu idioma: la lista se ordena y se filtra por ese nombre, y salta a él; al cambiar el nombre de una, se modifica ese nombre mientras la carpeta conserva el suyo (#370)
- El menú contextual es más corto: Nueva carpeta y Nuevo archivo están en un submenú Nuevo, el menú de una carpeta tiene un botón Nueva carpeta junto a Cortar y Copiar, y Mover a una carpeta nueva se puede desactivar en Configuración › Menú contextual (#190)
- Las entradas del menú contextual se pueden reordenar arrastrándolas en Configuración › Menú contextual, incluidos los comandos de Windows anclados, y la vista previa se actualiza mientras arrastras; Restablecer restaura el orden y vuelve a activar las entradas desactivadas (#263)
- Un submenú completo de "Más opciones", como Enviar a o el submenú propio de una aplicación, se puede anclar al menú principal con su botón para anclar, y allí se muestra como un submenú (#88)
- Una › antes de la unidad en la barra de direcciones despliega una lista con Inicio, Documentos, cada unidad con su espacio libre y los recursos compartidos de red que has abierto, para que puedas saltar a otra unidad desde la barra de direcciones (#354)
- Hacer clic con el botón derecho en una carpeta de la barra de direcciones muestra el mismo menú que en la barra lateral; en una unidad, tiene las entradas de la unidad y Propiedades (#257)
- Los teléfonos y otros dispositivos conectados por USB aparecen en Este equipo: puedes examinarlos, copiar archivos al PC y abrirlos. Por ahora, Arke solo lee de ellos, por lo que no cambia nada en el teléfono (#292)
- Los lectores de pantalla pueden usar más funciones de Arke: los menús, las listas desplegables y las tarjetas expandibles se abren con Enter (ordenar, opciones de vista, las listas de carpetas de la barra de direcciones, cada opción de configuración con una lista, "Más opciones"), la tecla de menú abre el menú contextual, la configuración lee sus descripciones y tiene encabezados, la configuración del menú contextual y las teclas de método abreviado tienen nombre, y Propiedades lee sus detalles (#322)
- Los resultados de búsqueda en subcarpetas y en todo Este equipo se pueden ordenar haciendo clic en el encabezado Nombre, Ubicación, Fecha de modificación o Tamaño; un tercer clic vuelve a ordenar por relevancia (#55, #217)
- Un botón Ordenar junto al selector de vista, y Ordenar por en el menú contextual de un espacio vacío, ordenan la lista por nombre, fecha, tipo, tamaño y más, en orden ascendente o descendente, en todas las vistas (#179)
- Las pestañas verticales muestran una barra de desplazamiento cuando no caben, y la pestaña activa se desplaza hasta quedar visible (#323)
- Las actualizaciones están firmadas: Arke solo instala descargas y solo muestra notas de actualización firmadas con su propia clave. Si GitHub va lento o está bloqueado, Configuración › Acerca de › Actualizaciones › Ruta de descarga envía las comprobaciones de actualizaciones y las descargas a través de un servidor réplica o un proxy HTTP que elijas, e indica cuándo ha tenido que usar GitHub directamente (#249)
- Las pestañas muestran el nombre del área de trabajo guardada desde la que se abrió la ventana o con el que se guardó por última vez, junto al encabezado Pestañas o, con las pestañas arriba, antes del botón Áreas de trabajo (#269)

### Correcciones

- Con "Abrir los elementos con un solo clic" activado, un nuevo interruptor debajo desactiva la selección del elemento en el que se detiene el puntero, como hace el Explorador de archivos en Windows 11; un dedo o un lápiz ya no seleccionan al pasar por encima (#46)
- Alt+doble clic en un elemento abre sus Propiedades, como en el Explorador de archivos (#337)
- `--api run` pone Arke en primer plano para los comandos que mueven el foco, como los cuadros de búsqueda y la paleta de comandos
- Mientras hay un cuadro de diálogo de confirmación abierto, ya no se puede hacer clic en nada de lo que hay detrás, ni pasar el puntero ni desplazarse, y cubre toda la ventana (#368)
- Los iconos de favoritos de la barra lateral se disponen en filas de cuatro, tres o dos según el ancho de la barra lateral, para que cada uno tenga espacio para un nombre legible, en lugar de cuatro por fila cuando hay más de seis (#371)
- Los archivos recientes de Inicio ahora siguen "Un solo clic para abrir": un clic selecciona y un doble clic abre (#308)
- La primera vez que se abre "Más opciones", una línea al final indica que la chincheta situada junto a un comando lo mantiene en el menú principal
- Una unidad o carpeta conocida de la lista de favoritos se muestra con su nombre e icono, como en los iconos ("Disco local (C:)" en lugar de "C:\") (#371)
- La opción anclada "Ejecutar como administrador" ya no aparece un instante en archivos para los que no corresponde, como los archivos zip, antes de desaparecer: un comando anclado se dibuja al abrirse el menú solo para los tipos de elementos en los que se mostró antes (#325)
- La Papelera de reciclaje, una vez quitada de los favoritos, se puede volver a añadir haciendo clic con el botón derecho en un espacio vacío de la barra lateral (#308)
- La Papelera de reciclaje ya no se cierra cuando se quita la unidad de la carpeta que hay debajo; solo la carpeta que hay detrás pasa a tu carpeta de usuario
- Los nombres y la columna Tipo se ordenan como lo hace el Explorador de archivos en tu idioma, incluidos el japonés, el chino y otras escrituras, los símbolos y los caracteres de ancho completo (#331)
- La tarjeta de configuración "Posición de las pestañas" ahora se llama "Pestañas y barra lateral"

## 0.8.1 (2026-11-23)

### Correcciones

- Arke genera la lista de "Enviar a" desde su carpeta: los comandos anclados de Enviar a se muestran al instante y nunca se pierden, "Mostrar más opciones" se abre más rápido y su submenú Enviar a siempre está completo; una lectura parcial de un origen ya no hace desaparecer un comando anclado (#278)
- Los comandos de Windows anclados que ya se han visto, como "Ejecutar como administrador", aparecen en el menú contextual en el momento en que se abre, en lugar de un instante después, con sus iconos incluso en el primer menú tras iniciar Arke; el menú de un elemento se lee mientras el botón derecho aún está pulsado (#325)
- "Mostrar más opciones" ya no espera a ningún submenú que una extensión aún esté rellenando: se abre con el resto, y esos submenús se rellenan justo después; cuánto tardó y qué quedó por rellenar se anota en el registro (#278)
- Justo después de que se ejecute un comando de "Mostrar más opciones", el siguiente clic con el botón derecho ya no espera alrededor de un segundo a que haya un nuevo proceso de menú: uno de reserva, que se mantiene en unos 0.5 MB hasta que se necesita, toma el relevo al instante (#278)
- Las listas agrupadas ya no muestran los encabezados de sección en lugares equivocados después de cambiar el nombre de un archivo, como cuando termina una descarga (#335)
- Pulsar Alt+Tab mientras se arrastran archivos ya no cancela el arrastre: los archivos continúan como un arrastre de Windows, por lo que se pueden soltar en la ventana a la que se cambia, como en el Explorador de archivos (#326)
- Un archivo cuyo nombre solo cambia de mayúsculas y minúsculas, o que se identifica por su nombre corto, ya no aparece dos veces hasta pulsar F5; la búsqueda también lo encuentra con su nuevo nombre (#310)
- La búsqueda en Este equipo usa menos memoria en sesiones largas: los archivos temporales creados y eliminados desde que se creó el índice ya no dejan registros. Una carpeta nueva eliminada con su contenido ya no deja esos archivos en los resultados de búsqueda hasta la siguiente actualización del índice. Las pestañas que nunca buscan ya no mantienen un subproceso de búsqueda
- Las vistas previas de PDF conservan como máximo 96 MB de páginas renderizadas entre todas las pestañas, en lugar de hasta 12 páginas en cada pestaña
- El panel de vista previa ya no conserva en la memoria de vídeo todas las imágenes que ha mostrado; antes, esta crecía unos 7 MB por imagen hasta que se reiniciaba Arke
- Un favorito con un nombre largo permanece en su icono, con el nombre cortado y mostrado completo en la información sobre herramientas, en lugar de dibujarse en la lista inferior, donde arrastrarlo de vuelta a los iconos no hacía nada y siempre acababan los nuevos favoritos con nombres largos. La lista conserva lo que mueves a ella (#174)
- "Anclar a Inicio" ya no aparece en "Mostrar más opciones": Windows solo permite que lo ejecute el Explorador de archivos, por lo que desde Arke siempre fallaba con "acceso denegado" (#344)
- El menú del espacio vacío de una carpeta tiene Propiedades, que abre la ventana de Arke para esa carpeta (como Alt+Enter sin nada seleccionado) en lugar del cuadro de diálogo del Explorador de archivos de "Mostrar más opciones"
- Las fuentes que solo tienen nombre en otro idioma (algunas fuentes chinas) aparecen en la lista de fuentes en lugar de quedar excluidas (#343)
- Si falla la descarga de una actualización, se indica el motivo (tiempo de espera agotado, nombre no resuelto, no se puede conectar) en lugar de mostrar un motivo vacío (#343)
- Actualizar o reiniciar el servicio de búsqueda ya no reconstruye todo el índice: cuando el servicio vuelve a estar disponible, la búsqueda reanuda el seguimiento de cambios donde lo dejó, incluidos los realizados mientras tanto (#343)
- La página de la Papelera de reciclaje muestra los elementos eliminados de unidades exFAT y FAT (la mayoría de las unidades portátiles) y permite eliminarlos definitivamente; antes solo mostraba elementos de unidades NTFS (#330)
- Un lápiz USB o una unidad portátil que se conecte mientras Arke está en ejecución aparece en la barra lateral de inmediato y desaparece al desconectarlo, en lugar de reflejarse solo tras un reinicio (#330, #356, #359)
- La desinstalación de Arke instalado con Scoop devuelve las carpetas al Explorador de archivos: Scoop ejecuta la desinstalación desde la carpeta de la versión mientras el registro apunta mediante su vínculo `current`, por lo que ambos se tomaban por copias distintas y las carpetas seguían abriéndose en el Arke eliminado
- Con el UAC desactivado (todos los programas, incluido el Explorador de archivos, se ejecutan como administrador), las carpetas abiertas desde otros programas vuelven a abrirse en Arke: solo se excluye una ventana del Explorador de archivos que se ejecute por encima del nivel de Arke (#343)
- La desinstalación de Arke conserva su carpeta de configuración cuando no se pudieron devolver las carpetas al Explorador de archivos, aunque se indique que se elimine la configuración: en ella está la copia de seguridad de lo que debe restaurarse, de modo que se puede volver a ejecutar la desinstalación para completarla, en lugar de dejar carpetas apuntando al Arke desinstalado (#360)

## 0.8.0 (2026-11-22)

### Funciones nuevas

- Al hacer doble clic en una carpeta del árbol de la barra lateral, esta se expande o se contrae, como en el Explorador de archivos; el primer clic sigue abriéndola. (#242)
- El árbol de carpetas de Este equipo sigue la carpeta en la que estás: se despliega hasta ella y la marca, desplazando la vista hasta ella si hace falta, y vuelve a cerrar lo que abrió al ir a otra ubicación. Las carpetas que hayas expandido manualmente permanecen abiertas. (#241)
- Los mosaicos de favoritos se mueven como los iconos de aplicaciones de un teléfono: el mosaico arrastrado se eleva bajo el puntero, los demás se deslizan a un lado para hacer sitio y, al soltarlo, queda en su nueva posición. Para quitar un favorito, arrástralo (un mosaico o una entrada de la lista) fuera de la barra lateral y suéltalo, como al sacar una aplicación del Dock de macOS; un distintivo de papelera indica que se quitará, y la notificación emergente posterior incluye Deshacer.
- Un favorito cuyo nombre no cabe en un mosaico se muestra como una fila bajo los mosaicos, en lugar de truncar el nombre. Conserva su posición entre los favoritos, por lo que vuelve a su mosaico cuando el nombre vuelve a caber (una barra lateral más ancha o un nombre más corto). (#174)
- Los favoritos se pueden renombrar: haz clic con el botón derecho en un mosaico o una fila de los favoritos › Renombrar. El nombre solo se muestra en el favorito (la carpeta conserva su propio nombre en el resto de lugares); un nombre vacío restaura el nombre de la carpeta. (#259)
- Al quitar la Papelera de reciclaje de la barra lateral, ahora se indica que está en la página Inicio, junto a las unidades. (#31)
- Favoritos, Este equipo y Red se pueden contraer por separado en la barra lateral haciendo clic en su encabezado; Arke recuerda cuáles están contraídos.
- Inicio muestra los mosaicos de favoritos, los mismos, en el mismo orden y con los mismos nombres que en la parte superior de la barra lateral, en lugar de un conjunto fijo de carpetas. (#173)
- Las vistas de iconos muestran la primera página de un PDF como miniatura. (#33)
- El panel de vista previa y Quick Look representan imágenes SVG y muestran el contenido de un archivo .gz simple: el nombre y el tamaño del archivo que contiene y su texto si es pequeño. (#174)
- Arrastra el separador entre la vista previa y sus detalles en el panel de vista previa para cambiar su tamaño; haz doble clic en él para restablecerlo. (#174)
- Ahora se puede iniciar sesión en un servidor WebDAV mediante http sin cifrar tras permitirlo para esa ubicación concreta; Arke advierte de que la contraseña se transmite por la red sin cifrar. (#252)
- Una opción de configuración permite elegir qué ocurre al cerrar la última pestaña: cerrar la ventana (opción predeterminada) o mostrar Inicio en esa pestaña. (#253, #255)
- Con «Abrir los elementos con un solo clic» activado, al mantener el puntero sobre un elemento, este se selecciona, como en el Explorador de archivos. (#46)
- Inicio oculta sus archivos recientes cuando «Mostrar archivos usados recientemente» está desactivado en Windows. (#92)
- Los lanzadores y scripts (ALTRun, Listary, AutoHotkey, PowerShell) pueden leer las ventanas, pestañas, carpetas y selección de Arke, abrir una carpeta con elementos seleccionados y ejecutar comandos mediante una única interfaz JSON: `WM_COPYDATA` a una ventana de clase `ArkeWindow` o `arke.exe --api`. Los comandos que modifican archivos no están disponibles. Consulta docs/integration.md. (#193)
- Las carpetas ancladas en Acceso rápido del Explorador de archivos ahora también aparecen en los favoritos de Arke. Si ya habías organizado los favoritos, solo se añadirán las carpetas que ancles a partir de ahora. Arke no modifica el Acceso rápido de Windows. (#45)
- Las operaciones finalizadas ya no muestran una notificación emergente; aparecen en el centro de operaciones. Solo se muestra una notificación de progreso para las operaciones que tardan más de un par de segundos. Al mover elementos a la Papelera de reciclaje se sigue ofreciendo Deshacer, y los fallos siguen mostrándose. (#266)
- Los iconos y las miniaturas llegan hasta 256 px con el control deslizante de tamaño o Ctrl+rueda del ratón, superando el tamaño extragrande. (#267)
- Al hacer clic con el botón derecho con Mayús pulsada se añaden a Más opciones los comandos de Windows que solo aparecen entonces (como Abrir una ventana de PowerShell aquí), como en el Explorador de archivos. (#272)
- En Inicio, los favoritos se pueden arrastrar para reordenarlos (la barra lateral refleja el cambio) y tienen el mismo menú contextual que en la barra lateral; las unidades y los archivos recientes también tienen menús contextuales. (#173)
- Las unidades de la barra lateral y de Inicio pasan a tener un menú de unidad: copiar ruta de acceso, abrir en Terminal o el Explorador de archivos, expulsar, Formatear, Liberador de espacio en disco y Propiedades.
- La barra lateral contraída ya no se abre al pasar el ratón por encima salvo que se active la opción (clic con el botón derecho en la columna o en Configuración); con ella activada, solo se abre cuando el puntero se queda quieto sobre la columna, de modo que desplazarse hacia una unidad o una pestaña y hacer clic en ella ya no abre la barra lateral.
- Arke ya está disponible en japonés, alemán, español y portugués de Brasil. Se ajusta al idioma de visualización de Windows o permite elegir uno en Configuración.

### Correcciones

- Al eliminar elementos en una unidad `subst` o en una unidad con la Papelera de reciclaje desactivada, ahora es Arke el que pide confirmación antes de eliminarlos permanentemente, en lugar de que Windows pregunte detrás de la ventana.
- Al eliminar algo demasiado grande para la Papelera de reciclaje, ahora Arke pregunta si debe eliminarse permanentemente, en lugar de que Windows pregunte detrás de la ventana; el resto se envía directamente a la papelera.
- Detalles agrupados mantiene sus secciones al expandir una carpeta en la lista; los elementos de la carpeta permanecen bajo ella, en su sección. (#279)
- Los menús contextuales y los menús desplegables tienen una sombra más pequeña y suave, más parecida a la de los propios menús de Windows. (#275)
- Los comandos de Windows anclados que proceden del registro (como Git Bash Here) o de aplicaciones como Windows Terminal, VS Code y Zed ahora se muestran y ejecutan en cuanto se abre el menú, en lugar de esperar a que se cargue todo el menú de Windows. (#278)
- Al arrastrar favoritos en la barra lateral: un favorito adopta la forma de la zona donde se encuentra, un mosaico sobre los mosaicos y una fila sobre la lista, y tanto los mosaicos como la lista le hacen sitio a su paso; mientras tiene forma de mosaico, la lista muestra dónde puede colocarse, y mientras tiene forma de fila, lo hacen los mosaicos. Si se suelta en una zona que no lo admite, vuelve a donde estaba, y Deshacer después de arrastrarlo fuera también lo devuelve allí. Hacer clic en un favorito ya no desplaza la barra lateral hacia abajo hasta el árbol de carpetas.
- Propiedades calcula mucho más rápido el espacio de una carpeta o unidad: desde el índice de búsqueda en una sola pasada cuando este hace el seguimiento de esa unidad (una unidad completa en bastante menos de un segundo); en caso contrario, la recorre con cuatro subprocesos (aproximadamente 2.6 veces más rápido en una unidad completa).
- Cuando el índice de búsqueda no cubre una unidad, Propiedades calcula el espacio de la unidad a partir de su tabla de archivos a través del servicio de indexación, como hace WizTree (C: pasa de más de un minuto a unos segundos). Para una carpeta grande, la tabla de archivos releva a un recorrido que lleva en marcha tanto tiempo como tardó en leerse la tabla la última vez en esa unidad, y se muestra el resultado del que termine primero; el otro se detiene de inmediato, de modo que una carpeta pequeña nunca espera a la tabla. En un disco duro, el recorrido cede el testigo a la tabla en lugar de que ambos lean a la vez.
- Al extraer un ZIP protegido con contraseña, se indica que el archivo tiene contraseña en lugar de decir que está dañado. (#282)
- En los cuadros de texto, también al renombrar, un doble clic selecciona una palabra y un triple clic lo selecciona todo. (#284)
- En Configuración, los botones + y Examinar para añadir un programa a Abrir con quedan alineados con el cuadro de texto. (#281)
- El panel de vista previa mantiene los detalles de una carpeta o un archivo (tipo, fechas, ubicación) debajo de su contenido, en lugar de mostrarlos solo hasta que se carga el contenido. (#290)
- Ctrl+click en una carpeta de la barra lateral, en Inicio o en la barra de direcciones la abre en una pestaña nueva en segundo plano, o Ctrl+Shift+click cambia a ella; en la lista de archivos, donde Ctrl+click selecciona, Ctrl+double-click hace lo mismo. El clic con el botón central también funciona ahora en la barra de direcciones. (#291)
- Un comando anclado del submenú propio de una aplicación en "Mostrar más opciones", como "Extraer aquí" de NanaZip o WinRAR, ahora aparece de inmediato, como los demás comandos anclados, en lugar de esperar a que se cargue el menú completo de Windows. (#283)
- Con "Abrir carpetas en Arke" activado, una ventana del Explorador de archivos abierta por otro programa (un lanzador que abre la Papelera de reciclaje, `explorer.exe <folder>`) pasa a Arke aproximadamente medio segundo después de aparecer, en lugar de permanecer en pantalla hasta dos segundos. (#285)
- La ordenación por tamaño calcula los tamaños de las carpetas desde la parte superior de la lista hacia abajo, en lugar de hacerlo en un orden aleatorio en el que una carpeta lenta podía retrasar las demás.
- Una pestaña arrastrada sobre otra ventana de Arke pasa a la ventana que hay bajo el puntero, también cuando las ventanas se superponen o las pantallas usan escalas diferentes; una ventana cubierta por otro programa ya no la recibe.
- Propiedades cuenta `C:\Users\Default` en lugar de mostrar 0, y los recuentos que omiten perfiles de otras personas que no se pueden leer (una unidad, `C:\Users`, el perfil de otra persona) ahora indican "al menos". En un disco mecánico, las carpetas se cuentan desde la tabla de archivos de la unidad de una sola pasada, en lugar de recorrerlas primero (solo se recorren cuando la tabla no puede contarlas), y las carpetas que la tabla de archivos no puede contar ya no se consultan en ella innecesariamente. "Adónde va el espacio" está presente desde que se abre Propiedades y se rellena cuando termina el recuento, en lugar de aparecer todo de una vez.
- Un PDF dañado ya no puede hacer que Arke deje de responder o se cierre inesperadamente mientras se cargan las miniaturas de una carpeta. La extracción de un zip con algunos archivos protegidos por contraseña ahora falla antes de empezar, en lugar de dejar una carpeta extraída a medias. Un archivo llamado simplemente `.gz` muestra un nombre en la vista previa, y los detalles de la vista previa muestran la fecha de modificación una sola vez, en lugar de dos.
- Los menús de las carpetas de la barra lateral y de Inicio ahora coinciden: los favoritos (mosaicos, filas de la lista y tarjetas de Inicio), las carpetas del árbol, las unidades y las ubicaciones de red tienen las mismas filas en el mismo orden, con Abrir en Terminal, Abrir en el Explorador de archivos, Copiar ruta y Propiedades para cada carpeta. Estos menús también tienen el mismo aspecto que el de la lista de archivos: un icono en cada fila, atajos a la derecha (Ctrl+click para "Abrir en una pestaña nueva") y líneas entre grupos. Los nombres de las unidades conservan su letra cuando se abrevian, el espacio libre de una unidad muestra información sobre herramientas y el espacio para "Agregar a favoritos" ya no queda cortado. Al arrastrar un favorito entre los mosaicos y la lista, solo se indica en la otra parte dónde puede colocarse, y el hueco de destino no se mueve mientras se acerca; la parte de origen simplemente se cierra. Las filas de la lista se apartan para hacerle sitio, como los mosaicos, y levantar una con los mosaicos fuera de la vista por el desplazamiento ya no empuja la lista hacia abajo. Cuando la barra lateral se desplaza hasta la carpeta actual, ya no deja una fila de mosaicos cortada por la mitad en la parte superior.
- Al trabajar en una carpeta dentro de un favorito o de una carpeta anclada, la barra lateral se mantiene en el favorito en lugar de desplazarse hasta la carpeta correspondiente en Este equipo (#307). Un nuevo interruptor en Configuración, en "Posición de las pestañas", junto con las demás opciones de la barra lateral, impide que Este equipo se abra en la carpeta actual (#299).
- Los nombres que empiezan por un símbolo como `_` o `(` se ordenan antes que los que empiezan por un dígito, como en el Explorador de archivos (#311).
- Los comandos anclados de extensiones de menú de terceros (como 7-Zip) se muestran en cuanto se abre el menú, en los mismos tipos de elemento en los que aparecían antes, en lugar de esperar a que se cargue la extensión. Un comando que la extensión no añade esta vez desaparece en cuanto esta responde. Los comandos anclados en un menú en cascada creado en el Registro (como los que crean los administradores de menús contextuales) tampoco esperan ya al menú completo de Windows: aparecen de inmediato y se ejecutan por su cuenta, incluidos los que una versión anterior había dejado al menú completo. En cuanto se ancla un comando, se registra su procedencia, por lo que aparece rápidamente ya en el menú siguiente. (#278)
- En una ventana estrecha, los chips de columna de Configuración › Ordenación y vista se ajustan en varias líneas en lugar de comprimir el título de la tarjeta hasta dejar una letra por línea (#313).
- Las unidades extraíbles (discos y memorias USB) muestran su nombre, como en el Explorador de archivos, en lugar de "Disco extraíble" (#315).
- Con las pestañas en la barra lateral, arrastra la línea entre las carpetas y las pestañas para dar más espacio a una u otra parte, como con las pestañas verticales de Firefox; Arke lo recuerda y un doble clic en la línea vuelve a repartir el espacio automáticamente.
- Al arrastrar un favorito entre los mosaicos y la lista: cambia de forma suavemente, con un ligero efecto de resorte; un mosaico y una fila ahora tienen un aspecto similar; un mosaico llevado a la lista y devuelto a su hueco vacío vuelve a convertirse en mosaico; y las filas de la lista ya no intercambian posiciones una y otra vez cuando el puntero permanece quieto entre ellas.
- La vista previa ya no representa imágenes externas a las que apunta un SVG cuando la etiqueta tiene un prefijo de espacio de nombres; los errores de formato de unidad ahora están traducidos; y un comando anclado del Registro sigue funcionando junto a un menú en cascada que tiene un comando con el mismo nombre.

## 0.7.3 (2026-11-20)

### Correcciones

- Las carpetas de red de un equipo cuyo nombre no usa el alfabeto inglés (chino, por ejemplo) vuelven a abrirse en lugar de mostrar "No se puede encontrar el servidor" y reintentar. Un servidor cuyo nombre Arke no puede resolver por sí mismo ya no se considera inaccesible antes de que Windows haya intentado localizarlo. (#262)
- Con carpetas expandidas en la lista, al soltar elementos sobre un archivo dentro de una carpeta expandida, estos se colocan en esa carpeta, no en la carpeta que la contiene. (#260)
- El desplazamiento con dos dedos en un panel táctil funciona de inmediato al pasar sobre una ventana de Arke en la que no se ha hecho clic, en lugar de hacerlo solo después de un clic. (#258)

## 0.7.2 (2026-11-20)

### Correcciones

- Cuando no se puede acceder a un servidor de red, el mensaje ya no se corta: ahora solo indica el motivo, que ya incluye el nombre del servidor.
- Mostrar archivo de configuración (Configuración › Acerca de) y guardar un informe de problemas como archivo ahora muestran el archivo en Arke, no en el Explorador de archivos.
- Abrir con… vuelve a funcionar en Windows 10: mostraba "No hay ninguna aplicación asociada con el tipo de archivo" en lugar de la lista de aplicaciones (#239).
- El registro ya no se llena de errores inofensivos cada vez que se cierra un menú o la ventana de Propiedades, por lo que los informes de problemas muestran los errores importantes.
- Mientras se carga una carpeta, la barra situada bajo la ruta ya no muestra el recuento de elementos de la carpeta anterior.
- La información sobre herramientas ya no empieza bajo la punta del puntero del ratón, donde la flecha tapaba parte de ella; se muestra debajo de este, como en el Explorador de archivos. La información sobre herramientas del botón de la barra lateral queda debajo del botón, como la de Atrás y Adelante. (#246)
- Al abrir una ubicación de red que Windows ya sabe que es inaccesible, ahora se avisa y se ofrece la opción Reintentar; la ubicación se abre cuando el servidor vuelve a estar disponible, en lugar de mostrar un número de error.

## 0.7.1 (2026-11-19)

### Correcciones

- Los menús desplegables de Configuración vuelven a abrirse justo debajo de su botón y con el mismo ancho, en lugar de una altura de botón más abajo, y se abren en el monitor correcto cuando el botón está a caballo entre dos monitores. El menú de un filtro de búsqueda se alinea con su botón, y al hacer clic en cualquier parte de ese botón se cierra. Los menús de carpetas › de la barra de direcciones se abren debajo de la barra, o por encima de ella cuando están cerca de la parte inferior de la pantalla. Los menús y desplegables abiertos con el ratón solo resaltan la opción situada bajo el puntero; las teclas de flecha siguen partiendo de la actual.
- Un archivo podía quedarse pegado al puntero después de abrirlo, cuando el programa con el que se abría capturaba la liberación del botón del ratón, y cada clic posterior lo movía. Ahora, un arrastre termina en cuanto el botón deja de estar presionado, y Esc siempre lo cancela.
- Pegar archivos copiados en una sesión de Escritorio remoto, un archivo adjunto de Outlook o un archivo dentro de una carpeta zip ahora funciona, en lugar de indicar que el portapapeles no contiene archivos. (#221)
- El panel de vista previa ahora se desplaza lateralmente en hojas de cálculo anchas y archivos CSV o TSV, con Shift+wheel, un deslizamiento lateral o una barra de desplazamiento en la parte inferior, mientras que la rueda normal sigue desplazando hacia arriba y hacia abajo.
- Los archivos cuyo tipo tiene su propio icono, como los scripts de AutoHotkey, ya no aparecen con un pequeño punto en lugar del icono.
- Las notas de la versión que se muestran antes de actualizar ahora usan el idioma de la interfaz, como hace Novedades después de la actualización.

## 0.7.0 (2026-11-19)

### Funciones nuevas

- "Mostrar más opciones" en el espacio vacío de una carpeta ahora muestra "Dar acceso a" con sus elementos, como hace el Explorador de archivos, y ya no tarda unos 1.5 segundos en hacerlo. Los submenús de Windows que solo se rellenan al abrirse se conservan y se rellenan al abrirlos. (#129)
- Los archivos arrastrados desde programas que no los conservan en disco, como archivos adjuntos y mensajes de Outlook, imágenes de un navegador o archivos dentro de una carpeta zip, ahora se guardan en la carpeta en la que se sueltan, con el progreso y la opción Cancelar en el centro de operaciones. (#206)
- Los recursos compartidos de red en la búsqueda de Este equipo se indexan y se buscan mucho más rápido: las carpetas se enumeran varias a la vez en lotes grandes, un recorrido diario vuelve a enumerar solo las carpetas que pueden haber cambiado, y la búsqueda de nombres o contenido de archivos dentro de un recurso compartido indexado toma los archivos del índice en lugar de recorrer el recurso compartido. Los resultados aparecen mientras el primer recorrido aún está en curso. Las instantáneas de un NAS se omiten dondequiera que aparezcan, y un recurso compartido abierto tanto como unidad de red asignada como mediante `\\server\share` se indexa una sola vez.
- Vaciar la Papelera de reciclaje y eliminar elementos de ella de forma permanente ahora se ejecutan como una operación propia de Arke, sin cuadros de diálogo de Windows: progreso y Cancelar en una notificación y en el centro de operaciones, y los elementos que no se pueden eliminar se indican mientras los demás siguen adelante. Los elementos que Windows notificaba como "Elemento no encontrado" (nombres terminados en punto, datos que ya no existen) ahora se eliminan.
- Una pestaña anclada conserva su carpeta: al abrir otra carpeta desde ella (una subcarpeta, la barra de direcciones, la barra lateral), se abre en su lugar una pestaña nueva junto a ella, y Atrás desde esa pestaña vuelve a la pestaña anclada
- Al abrir una carpeta en una pestaña nueva, se activa la pestaña que ya la muestra en lugar de abrir otra; "Una pestaña por carpeta" en Configuración desactiva este comportamiento, y Duplicar pestaña sigue creando una copia
- El menú contextual de una pestaña permite anclar su carpeta a la barra lateral o desanclarla si ya está allí
- Opción en Configuración para elegir qué hace Ctrl+T: abrir el cuadro Ir a la carpeta, abrir una pestaña nueva con Inicio o abrir una pestaña nueva en la carpeta actual (#90)
- Haz clic con el botón derecho en el botón Atrás o Adelante para listar las carpetas anteriores o posteriores y elige una para ir a ella en un solo paso (#152)
- Las unidades de red asignadas, las ubicaciones de red recientes y las ubicaciones remotas guardadas se pueden renombrar: haz clic con el botón derecho en una de ellas en la barra lateral o en Inicio y elige Cambiar nombre (o pulsa F2 mientras está abierta). El nombre se conserva solo en Arke, por lo que la etiqueta de unidad propia de Windows no se cambia nunca, y se muestra en la barra lateral, Inicio, la barra de rutas, los títulos de las pestañas y de las ventanas y el ámbito de búsqueda. Deja el nombre vacío para recuperar el predeterminado.
- Los cuadros de texto ahora tienen un menú contextual con Deshacer, Cortar, Copiar, Pegar, Eliminar y Seleccionar todo, tanto en el cuadro para cambiar el nombre como al editar la dirección. Ctrl+Z deshace lo escrito en un cuadro de texto.
- Modo de ventana única, activado de forma predeterminada: al abrir carpetas desde otras aplicaciones, usar Win+E o volver a iniciar Arke, se abre una pestaña en la última ventana utilizada ("Abrir en una ventana nueva" sigue abriendo una). Últimas pestañas ahora recuerda todas las ventanas abiertas, no solo la última cerrada, y las restaura todas.
- La barra de rutas ahora ocupa la fila del título hasta el cuadro de búsqueda: haz clic en su parte vacía para escribir una ruta, arrástrala para mover la ventana o haz doble clic en ella para maximizar la ventana. El cuadro de búsqueda se expande con textos largos en lugar de cortarlos y, con el panel de vista previa abierto, el espacio que lo precede se alinea con el separador de la vista previa. (#120)
- Las actualizaciones ahora se descargan silenciosamente en segundo plano y se instalan la próxima vez que se reinicie Arke: al salir de Arke, al reiniciar Windows o tras media hora en segundo plano sin ninguna ventana abierta. En lugar de una ventana emergente, la entrada de Configuración de la barra lateral muestra "Reiniciar para actualizar"; no se instala nada mientras se copian archivos y no se descarga nada con una conexión de uso medido.
- Se ha añadido una escala de la interfaz (80% a 150%) en Configuración, dentro de Apariencia, y la posibilidad de cambiar el tamaño de la barra lateral arrastrando su borde derecho (haz doble clic en el borde para restablecerlo). (#204)
- Ctrl+Shift+P abre una paleta de comandos: busca cualquier comando de Arke por su nombre, consulta su método abreviado y pulsa Enter para ejecutarlo (escribir > en el cuadro de Ctrl+T hace lo mismo). Configuración incluye una nueva página de Métodos abreviados de teclado donde puedes asignar tu propia combinación de teclas a un comando, intercambiarla con el comando que ya la usa y restablecer uno o todos los métodos abreviados.
- Los menús ahora se abren en ventanas propias, como los menús de Windows: los menús contextuales y sus submenús, los menús de las pestañas, de la barra lateral y del historial, el menú de edición de los cuadros de texto, el menú de carpetas de la barra de direcciones, el menú de la Papelera de reciclaje y los menús desplegables de Configuración. Cerca del borde de la ventana ya no se comprimen y pueden extenderse más allá de ella hasta el borde de la pantalla; un submenú que no cabe a la derecha se abre a la izquierda de su propio menú en lugar de saltar más allá de todos los menús abiertos.
- Propiedades ahora es una ventana ancha propia de Arke (Alt+Enter o Propiedades en los menús): una imagen o un icono con acciones rápidas en la parte superior y dos columnas de tarjetas para la información general, las fechas y horas, los atributos y la seguridad (desbloqueo y SHA-256 bajo demanda) y, para carpetas, unidades y varios elementos, una barra que muestra cómo se distribuye el espacio. Las ventanas estrechas pasan a una sola columna. Todos los cambios se aplican a la vez, y un botón abre las Propiedades propias de Windows para lo demás.
- Arrastra una pestaña fuera de la lista de pestañas o de la barra de pestañas para abrirla en una ventana nueva en el lugar donde la sueltes, con su vista dividida y su historial de navegación hacia atrás/adelante; suéltala en otra ventana de Arke para moverla allí. También funciona con el modo de ventana única activado.
- Arrastra archivos y carpetas a una pestaña de la barra lateral o de la barra de pestañas: la pestaña pasa al frente tras una breve pausa con el puntero encima y, al soltarlos, los mueve o copia a su carpeta, con las mismas teclas y la misma etiqueta de colocación que al soltarlos en una carpeta. (#32)
- Las carpetas ahora se pueden añadir a los favoritos de la barra lateral (primero los mosaicos y luego la lista inferior): "Agregar a favoritos" en el menú contextual de una carpeta o de una pestaña, o arrastra una pestaña, o una carpeta desde Arke o el Explorador de archivos, a los mosaicos o a la lista, donde una marca indica el lugar de colocación. La lista situada debajo de los mosaicos ahora se llama Favoritos, y "Anclar" es solo para pestañas.
- Nueva barra superior: el cuadro de búsqueda está centrado en la fila del título y busca en el panel activo, y cada panel tiene su propia fila con Subir, su barra de rutas, su filtro y sus botones de vista. La vista dividida mantiene un filtro independiente a cada lado, que se muestra en ese lado como un chip sólido y, en un panel estrecho, los botones de la selección se agrupan en un menú "⋯". Con las pestañas en la parte superior, la fila del título permanece arriba y las pestañas van debajo, como en VS Code. (#216)

### Correcciones

- El panel activo de la vista dividida se marca con un contorno fino del color de énfasis en lugar de un tinte, la fila del panel ya no repite la consulta del filtro y un cuadro de búsqueda estrecho muestra un marcador de posición corto.
- La ordenación por Tipo ahora sigue el nombre de tipo que se muestra en la columna, como en el Explorador de archivos, en lugar de la extensión. Los tipos para los que Arke no tiene un nombre muestran el que les asigna Windows (como "Dibujo de AutoCAD"). Los archivos cuyo icono registrado es el propio archivo ahora lo muestran.
- Mientras se carga el fotograma de vista previa de un vídeo, el panel de vista previa y Quick Look ahora muestran el mismo marcador de posición de imagen con pulsación que en las imágenes, en lugar de barras con aspecto de texto.
- El título de la ventana ahora sigue la pestaña activa: al volver a una pestaña, el nombre de la carpeta de la otra pestaña ya no permanece en el título ni en la barra de tareas.
- La ordenación por tamaño ya no reordena continuamente la lista mientras se calculan los tamaños de las carpetas: las filas permanecen en su sitio y la lista se reordena una sola vez, cuando se conocen todos los tamaños.
- La configuración ya no vuelve a los valores predeterminados cuando el archivo de configuración se lee lentamente (por ejemplo, `%APPDATA%` en una unidad de red) y mientras tanto se abre una carpeta. Las ventanas que estaban en una segunda pantalla se vuelven a abrir en ella en lugar de en la pantalla principal.
- Al abrir un área de trabajo guardada, ya no se abre una segunda copia de una pestaña anclada cuando el nombre de la carpeta está escrito de forma diferente (con otro uso de mayúsculas y minúsculas o una barra diagonal inversa al final).
- La opción de configuración "Abrir carpetas en Arke" ahora indica que también hace que "Mostrar en la carpeta" en otros programas (navegadores, editores) abra Arke. (#215)
- Los cuadros de texto ahora permiten trabajar por palabras con Ctrl: Ctrl+Left/Right mueve el cursor, Ctrl+Shift+Left/Right selecciona, Ctrl+Backspace/Delete borra y Shift+Home/End selecciona hasta el principio o el final. En una ruta, cada nombre de carpeta es una palabra. (#219)
- El contorno del mosaico de la carpeta actual en la barra lateral ya no se corta en el borde. (#220)
- Si la extracción de un archivo se interrumpe a la mitad, ya no queda una copia dañada del archivo en el que se detuvo. En Windows 10, esto ocurría con archivos RAR que el propio lector de Windows no puede descodificar por completo; ahora Arke lo indica. Cancelar una extracción también elimina el archivo que se estaba escribiendo. (#229)
- En Configuración › Apariencia, la escala de la interfaz y la densidad de la lista ahora son dos filas con etiqueta en su tarjeta, en lugar de dos menús desplegables sin etiqueta uno al lado del otro. (#230)
- Con las pestañas en la parte superior, cuando no caben todas, ahora se desplazan lateralmente (también con la rueda del ratón) y la pestaña activa se desplaza hasta quedar visible, en lugar de que las últimas queden cortadas e inaccesibles.

## 0.6.2 (2026-11-18)

### Correcciones

- Los archivos de tipos para los que Arke no tiene un icono propio, como los dibujos CAD (.dwg), muestran el icono del programa registrado para ellos, como en el Explorador de archivos, también en recursos compartidos de red
- Las unidades de red asignadas se nombran como en el Explorador de archivos, "share (\\server)" o con tu propia etiqueta, en lugar de llamarse todas "Unidad de red".
- Se ha cambiado el icono del botón de operaciones con archivos por un icono de historial para que ya no parezca una marca de verificación pendiente
- Abrir con… ahora abre el mismo cuadro de diálogo Elegir otra aplicación que el Explorador de archivos, para que puedas elegir Siempre y seguir usando esa aplicación para el tipo de archivo
- Un nombre de carpeta demasiado largo para la barra de direcciones se corta con puntos suspensivos en lugar de invadir la barra de título contigua
- Los archivos arrastrados desde una carpeta a aplicaciones de chat como WeChat llevan los mismos datos del shell que al arrastrarlos desde el Explorador de archivos: la carpeta y sus elementos, en lugar de rutas de acceso completas bajo el escritorio
- Configuración ahora ofrece "Espacio abre QuickLook" siempre que QuickLook esté en ejecución, incluidas las copias portátiles y de Microsoft Store, y encuentra QuickLook instalado en una carpeta elegida durante la instalación
- Arrastrar un archivo fuera de una ventana de Arke que está detrás de otro programa ya no trae Arke al frente, por lo que una ventana maximizada de Arke no tapa la ventana de chat en la que se suelta el archivo; como en el Explorador de archivos, Arke pasa al frente al hacer clic en ella
- Las imágenes abiertas desde Arke en la aplicación Fotos permiten pasar a la imagen anterior o siguiente de la carpeta con las flechas, en el orden de clasificación de Arke, como al abrirlas desde el Explorador de archivos

## 0.6.1 (2026-11-18)

### Correcciones

- Un comando anclado en la parte superior del menú contextual desde "Mostrar más opciones" ahora aparece de inmediato, en lugar de esperar a todas las extensiones del menú de Windows: su extensión se lee por separado. El primer menú que se abre después de anclarlo averigua de qué extensión se trata. El tiempo que tarda cada extensión se escribe en el registro para encontrar la que sea lenta. (#129)
- El proceso en segundo plano que lee el menú contextual de Windows se sustituye después de 100 menús, de modo que los subprocesos que algunas extensiones de Windows dejan en cada menú (Carpetas de trabajo) ya no se acumulan mientras Arke se ejecuta durante días.
- Las unidades de red asignadas que Windows no había vuelto a conectar tras un reinicio ahora se abren de nuevo, como en el Explorador de archivos
- Con «Abrir ventanas nuevas en» establecido en «Últimas pestañas», una ventana que se abre cuando Arke ya está en ejecución muestra Inicio en lugar de la carpeta del usuario (#178)
- La creación del índice de búsqueda consume menos memoria en su punto máximo, y la memoria reservada para los cambios se libera una vez que estos se incorporan al índice
- La comprobación de actualizaciones funciona cuando muchas personas comparten una misma dirección (colegio, oficina, cafetería): cuando se agota el límite de la API de GitHub, Arke lee en su lugar la fuente de la página de versiones (#183)
- Los comandos que las aplicaciones añaden únicamente al menú del espacio vacío de una carpeta, como «Search Everything...» de Everything, vuelven a ejecutarse en lugar de indicar que no hay ninguna aplicación asociada (#184)

## 0.6.0 (2026-11-17)

### Funciones nuevas

- La barra lateral se contrae a una columna estrecha de iconos con Ctrl+B o el botón de su parte superior: Inicio, el acceso rápido, las carpetas ancladas, la Papelera de reciclaje y Shelf, las unidades (como C:, D:...), atrás y adelante, las pestañas verticales y Configuración siguen a un clic, y muestran sus nombres al pasar el puntero por encima. Al dejar el puntero sobre la columna, la barra lateral completa se abre sobre el contenido hasta que lo apartas; haz clic con el botón derecho en la columna para desactivar esta opción. Arke recuerda el estado en que la dejaste. (#91) (#122)
- Haz clic de nuevo en el nombre del elemento seleccionado (no es un doble clic) para cambiarle el nombre, como en el Explorador de archivos. (#89)
- Los vídeos muestran un fotograma como miniatura en las vistas de iconos, la misma imagen que muestra el Explorador de archivos (obtenida de Windows, por lo que los formatos funcionan igual que allí). Se genera en un proceso independiente en segundo plano, de modo que un vídeo dañado o un códec que no funciona bien no puedan ralentizar Arke ni hacer que se cierre inesperadamente. (#36)
- Las miniaturas se mantienen pequeñas y comprimidas en memoria y en disco, por lo que una carpeta de imágenes ya vistas se completa al instante, incluso después de reiniciar Arke, y al volver atrás con el desplazamiento no hay parpadeos. Las carpetas grandes consumen mucha menos memoria: desplazarse por 3,000 imágenes ahora requiere aproximadamente la mitad que antes. Configuración › Archivos y carpetas muestra el tamaño de la caché junto a «Mostrar miniaturas», con un botón para borrarla. (#95)
- El panel de vista previa muestra completos el nombre, el tipo y las fechas de un archivo, ajustándolos en un panel estrecho en lugar de cortarlos, y también incluye su tamaño y fecha de creación. En Quick Look (Espacio), un nombre demasiado largo para la barra de título se muestra completo al pasar el puntero.
- En Quick Look (Espacio), Ctrl+rueda (o Ctrl+= y Ctrl+-, Ctrl+0 para 100%) permite ampliar o reducir el texto, Markdown, los documentos de Word, las hojas de cálculo, las diapositivas, los listados de archivos comprimidos y carpetas, y las páginas PDF; el zoom se mantiene al pasar de un elemento a otro. En un PDF o una presentación, la rueda pasa las páginas, desplazando primero hasta el final una página ampliada. En las imágenes, la rueda sigue controlando el zoom.
- Con QuickLook instalado, Configuración ofrece «Espacio abre QuickLook» junto al interruptor del panel de vista previa: Espacio muestra entonces la vista previa del elemento en QuickLook en lugar de la vista rápida de Arke, y una segunda pulsación de Espacio la cierra.
- Las columnas de la vista de columnas se pueden redimensionar: arrastra el separador del borde derecho de una columna o haz doble clic en él para ajustar la columna al nombre más largo. Los anchos se recuerdan para cada carpeta, y los nombres cortados por una columna estrecha se muestran completos al pasar el puntero
- El panel de vista previa permite recorrer todas las páginas de un PDF y enumera todas las diapositivas de un archivo de PowerPoint, no solo la primera
- En una pestaña dividida, el menú contextual de los archivos y las carpetas incluye «Copiar al otro panel» (Alt+C) y «Mover al otro panel» (Alt+M).

### Correcciones

- El texto del informe de Notificar un problema se desplaza con la rueda del ratón antes que la página y muestra una barra de desplazamiento
- Las columnas de la vista Detalles vuelven a caber junto al panel de vista previa: la columna Nombre se estrecha para dejar espacio a las demás columnas, por lo que la última columna ya no se corta en el borde del panel de vista previa
- Al arrastrar archivos a una ventana situada encima de Arke, como una barra de herramientas de un lanzador o una ventana siempre encima, ahora se sueltan allí en lugar de moverse a la carpeta de Arke que hay debajo. (#128)
- La búsqueda en una ubicación de red ya no recorre las carpetas de instantáneas, de la Papelera de reciclaje y de miniaturas de un NAS (como `#snapshot`, `#recycle` y `@eaDir` de Synology), y se detiene a los 2 millones de elementos. En un recurso compartido con instantáneas, la indexación podía prolongarse durante horas, con un núcleo de CPU ocupado y un consumo de memoria de Arke cada vez mayor.
- Arke permanece en reposo cuando no hay cambios: Arke, ya esté inactivo, minimizado o solo en la bandeja, ya no se redibuja con cada actualización de la pantalla (antes se despertaba más de mil veces por segundo). Cuando no hay ninguna ventana abierta, también libera la memoria de las miniaturas y se ejecuta con prioridad en segundo plano, y el anillo de progreso de las operaciones con archivos requiere menos recursos para dibujarse.
- Enviar miles de archivos sueltos a la Papelera de reciclaje a la vez es mucho más rápido, y Cancelar ahora detiene la operación.
- La reconstrucción del índice de búsqueda también espera mientras el Ahorro de energía de Windows está activado, incluso con el equipo conectado a la corriente, y se adapta cuando se activa o se desactiva.
- Las miniaturas de fotos grandes consumen mucha menos memoria: los JPEG se descodifican a un tamaño reducido y las imágenes grandes se descodifican de una en una.
- El proceso auxiliar de Más opciones ya no se despierta 33 veces por segundo mientras está inactivo.
- La búsqueda en Este equipo ya no indexa dos veces una unidad creada con subst ni una segunda letra asignada a la misma unidad.
- Cuando cambian muchos archivos, el índice de búsqueda integra los cambios en lugar de volver a leer toda la unidad, algo que, en una unidad con mucha actividad, solía llevar decenas de segundos aproximadamente cada hora. El registro ahora indica por qué se produce cada reconstrucción completa.
- El índice de búsqueda guarda su progreso con menos frecuencia, lo que reduce las escrituras en disco en unidades con mucha actividad a aproximadamente una cuarta parte.
- El servicio de indexación en segundo plano espera a que se produzcan cambios en lugar de comprobar cada 300 ms, y se ejecuta en modo de eficiencia con prioridad de memoria baja.
- Escribir en la búsqueda de Este equipo ya no inicia un subproceso por núcleo de CPU con cada pulsación, y las consultas reemplazadas mientras se escribe se detienen en lugar de ejecutarse hasta el final.
- Las carpetas que reciben miles de archivos nuevos a la vez, como al extraer un archivo comprimido, ahora los muestran en lugar de conservar la lista anterior
- El cálculo del tamaño de las carpetas consume mucha menos CPU: solo se miden las carpetas que aparecen en pantalla, los resultados recientes se reutilizan al volver atrás o entrar en una subcarpeta, y se miden como máximo dos carpetas a la vez
- Las pestañas abiertas ya no se despiertan 20 veces por segundo cada una para vigilar su carpeta
- Las carpetas grandes procesan muchos cambios a la vez sin volver a enumerar todo su contenido
- Configuración › Búsqueda ya no incluye el tamaño del diario de cambios: Windows puede ampliar el diario de una unidad, pero no volver a reducirlo, y Arke no necesita un diario más grande. Si has ampliado uno, docs/change-journal.md explica cómo revertirlo. (#150)
- En Configuración › Búsqueda, la rueda del ratón ahora desplaza la página mientras el puntero está sobre las secciones atenuadas que se muestran cuando la búsqueda en todo el equipo está desactivada.
- La búsqueda ya no encuentra archivos de una carpeta que se ha eliminado y vuelto a crear, o que se ha sustituido por otra carpeta con el mismo nombre (como hacen las herramientas de compilación y los actualizadores de aplicaciones).
- La búsqueda ya no pasa por alto cambios cuando la supervisión de carpetas se desborda poco después de una reconstrucción, ni cuando el servicio de búsqueda pierde su posición mientras se actualiza el índice: ahora la reconstrucción se realiza a continuación en lugar de omitirse. Cuando el diario de cambios se elimina una y otra vez (algunas herramientas de limpieza lo hacen), las reconstrucciones se espacian más en el tiempo.
- Cuando el servicio de búsqueda se instaló con una versión anterior de Arke, Configuración › Búsqueda ofrece actualizarlo: las actualizaciones de Arke no reemplazan la copia que usa el servicio, por lo que este seguía ejecutando la versión anterior.
- En una ventana de poca altura, el panel de vista previa asigna menos altura a la vista previa para que el nombre del archivo y los detalles situados debajo quepan en la ventana, en lugar de quedar cortados en la parte inferior.
- Al volver a una carpeta ordenada por tamaño, la carpeta de la que se venía conserva su posición mientras se vuelve a calcular su tamaño, en lugar de pasar al final. (#161)
- Actualizar el servicio de búsqueda desde Configuración ya no falla con el error "archivo en uso" mientras el servicio está en ejecución.
- La barra lateral se desliza al contraerse o expandirse con Ctrl+B, y una fila cortada en la parte inferior de las ubicaciones o las pestañas de la barra lateral se atenúa para indicar que hay más contenido debajo.
- Retoques en las nuevas funciones de 0.6: la barra lateral que se abre sobre el contenido entra deslizándose y se desvanece al salir, y permanece abierta si el puntero vuelve directamente; un movimiento rápido hasta la esquina superior derecha de una ventana maximizada ilumina Cerrar; los vídeos muestran un fotograma en el panel de vista previa y en Quick Look; en una ventana baja, las páginas de un PDF se ajustan a la vista previa y sus detalles muestran una barra de desplazamiento; las páginas PDF que aún se están representando emiten un pulso; la columna principal de la vista de columnas ya no expulsa a la actual en una ventana más pequeña; y la línea de "más elementos" sigue el zoom de Quick Look.
- Mover elementos a la Papelera de reciclaje ya no muestra más elementos procesados que los seleccionados. Cuando una carpeta tenía un archivo en uso o Windows preguntaba si se debía eliminar permanentemente, el recuento podía superar el número de elementos seleccionados.
- Abrir muchas pestañas verticales ya no comprime las ubicaciones de la barra lateral (Este equipo, Red): la lista de pestañas es la primera en reducirse, hasta un mínimo de tres, y se puede desplazar. Solo cuando la ventana es demasiado baja incluso para eso se reducen también las ubicaciones.
- Al contraer y expandir la barra lateral se hace un fundido encadenado entre la barra lateral completa y la columna de iconos mientras esta se desliza, en lugar de cambiar de una a otra al final.
- Las unidades de disquete (A: y las unidades de disquete USB) se enumeran en Este equipo y en Inicio, como hace el Explorador de archivos, con o sin disco, y nunca se accede a ellas solo para mostrar la lista. Las unidades extraíbles omitidas por no tener disco ahora se anotan en el registro. (#125)
- Los archivos arrastrados desde 7-Zip, NanaZip y otros gestores de archivos comprimidos ahora llegan correctamente: Arke vuelve a solicitárselos al origen al soltarlos, momento en el que dichas aplicaciones los extraen, y los recoge antes de que estas eliminen sus copias temporales. (#168)
- La vista previa de un archivo comprimido enumera cada carpeta justo antes de su contenido, con las carpetas antes que los archivos y los nombres en orden, como el Explorador de archivos; también se enumeran las carpetas que el archivo comprimido solo menciona en rutas.
- Cuando la ventana está maximizada, la esquina superior derecha de la pantalla y el borde superior situado sobre los botones de la ventana ahora forman parte del área de esos botones, de modo que un movimiento rápido del ratón hasta la esquina seguido de un clic cierra Arke, como en otras aplicaciones de Windows.
- Los menús contextuales y submenús se abren más rápido: un fundido breve en el sitio, en lugar de una entrada deslizante.

## 0.5.2 (2026-11-16)

### Correcciones

- Consume mucha menos memoria con gráficos integrados: una ventana maximizada ya no mantiene unos 70 MB de búferes de dibujo que rara vez necesita.
- Este equipo muestra las carpetas en la nube como el panel de navegación del Explorador de archivos: un proveedor que registra una raíz de sincronización para cada carpeta sincronizada (como Nutstore) solo muestra la carpeta que ancla allí. (#93)
- Al cerrar Configuración, Inicio u otra página que se abrió en su propia pestaña, se vuelve a la pestaña desde la que se abrió, no a la pestaña contigua.
- El menú de filtros del panel de búsqueda (Tipo, Tamaño, Fecha de modificación) ahora se cierra al hacer clic en cualquier lugar fuera de él, incluso en un espacio vacío del panel.
- Los archivos arrastrados fuera de Arke ahora incluyen la misma lista de elementos que los arrastres del Explorador de archivos, por lo que las aplicaciones que solo leen esa lista (como los accesos directos de las barras de herramientas de lanzadores) los reciben. (#109)
- Un menú contextual o submenú (como Más opciones) más alto que la ventana ya no se recorta: permanece dentro de la ventana y se puede desplazar, y las teclas de dirección permiten desplazarse hasta el elemento resaltado. (#114)
- Informar de un problema abre el formulario de errores de GitHub con tu versión, la compilación de Windows, la configuración y las últimas líneas del registro ya incluidas, por lo que no hay que pegar nada. Un nuevo botón Mostrar archivo de registro abre el registro en sí.
- Arke ahora siempre se abre donde indica Configuración › Inicio (Inicio, última ubicación o últimas pestañas). Al iniciarse sin ninguna carpeta, podía quedarse en la carpeta del usuario cuando su configuración se leía más rápido o más despacio de lo habitual. (#116)

## 0.5.1 (2026-11-16)

### Correcciones

- Ctrl+W en la última pestaña cierra la ventana, como en el Explorador de archivos, en lugar de mostrar primero Inicio. Una ventana cerrada en Inicio se vuelve a abrir en Inicio al restaurar sus pestañas. (#98)
- Después de que Arke se actualice, vuelve a abrirse con las pestañas que tenías abiertas.
- En Inicio, Configuración, la Papelera de reciclaje y Novedades, Ctrl+K, Ctrl+F, Ctrl+Shift+F, Ctrl+L, Alt+Up y Alt+Left/Right funcionan: la página se hace a un lado (si se abrió una pestaña solo para ella, se cierra) y la combinación de teclas actúa sobre la carpeta. (#77)
- Al pulsar Enter en una carpeta de los resultados de búsqueda, esta se abre con el cursor en la lista, en lugar de dejar el foco en el cuadro de búsqueda y sus opciones abiertas. (#76)
- Un nombre de archivo largo ya no hace que el menú contextual sea muy ancho: Comprimir en y Extraer en lo acortan por el medio y conservan la extensión. (#87)
- El panel de opciones de búsqueda está más ordenado: todo se alinea en un mismo borde, las secciones de ámbito y filtros están más separadas, y Buscar en el contenido de los archivos aparece atenuado, claramente desactivado cuando no se puede usar.
- Con Inicio o Configuración abiertos, la barra lateral ya no marca también la carpeta que queda debajo como la ubicación actual, y al hacer clic en esa carpeta en la barra lateral ahora se abre. (#98)

## 0.5.0 (2026-11-15)

### Funciones nuevas

- Las vistas previas de Markdown ahora se parecen a un README en GitHub: negrita, cursiva, código y enlaces (Ctrl+clic para abrir), encabezados, listas anidadas y de tareas, citas, tablas y bloques de código resaltados. En Quick Look, los documentos de Markdown y Word se muestran sobre una página. El panel de vista previa muestra el tipo y el tamaño del elemento bajo su nombre, botones para abrirlo, elegir la aplicación, copiar su ruta y ver sus propiedades, y el resto de sus detalles debajo, cada uno con un icono; las ubicaciones largas se ajustan a varias líneas. La información sobre herramientas es más sutil.
- El tema oscuro es más sobrio: fondo casi negro y texto más suave, también con Mica activado. Las filas seleccionadas destacan por igual con cualquier color de énfasis.
- Desliza dos dedos a la izquierda o a la derecha en un panel táctil de precisión para retroceder y avanzar, como en un navegador. No ocurre lo mismo al inclinar lateralmente la rueda del ratón, y se puede desactivar en Configuración › Archivos y carpetas. (#70)
- Configuración › Apariencia › Tema incluye Gris oscuro, el tema oscuro de Arke 0.4, junto al nuevo tema Oscuro, casi negro.

### Correcciones

- Al hacer clic dentro del cuadro para cambiar el nombre ahora se desplaza el punto de inserción, en lugar de finalizar el cambio de nombre, y el doble clic allí ya no abre el archivo. (#69)
- Las vistas previas de texto y CSV ya no aparecen vacías cuando el archivo divide las líneas con un CR aislado (como las antiguas exportaciones de Excel para Mac) o contiene avances de página, tabulaciones verticales o caracteres NEL. Ahora todos ellos inician una nueva línea.
- Rechazar la solicitud de aprobación de Windows al actualizar una copia de Arke instalada para todos los usuarios ya no cierra Arke. La aplicación permanece abierta, el aviso de actualización indica que esta no se realizó y ofrece Reintentar, y Configuración › Acerca de muestra "No actualizado".
- Win+E ahora abre Arke igual que al iniciarlo, siguiendo la opción "Las nuevas ventanas se abren en" (tus últimas pestañas cuando se selecciona esa opción), en lugar de abrir siempre Inicio. (#73)
- Se corrigió un cierre inesperado poco frecuente: si el texto de un cuadro cambiaba mientras se seleccionaba con el ratón (por ejemplo, al completar con Tab la barra de direcciones durante un arrastre), la siguiente tecla pulsada podía cerrar Arke.
- Las vistas previas de Markdown ya no aparecen vacías en archivos guardados con saltos de línea de CR aislados, y un párrafo con avances de página ya no desaparece.
- La búsqueda en todo el equipo enumera en un orden fijo los archivos añadidos desde la indexación cuando coinciden igual de bien, de modo que los mismos resultados permanecen en los primeros puestos.
- En una ventana baja, la lista de pestañas verticales ya no desaparece bajo las ubicaciones de la barra lateral: ambas partes se desplazan de forma independiente y al menos tres pestañas permanecen visibles.
- Al retroceder desde una carpeta abierta desde Inicio ahora se vuelve a Inicio, como en un navegador, y al retroceder en Inicio se muestra la carpeta desde la que se abrió. (#70)
- Al quitar una copia de Arke mientras otra está instalada o en ejecución (por ejemplo, una copia portátil junto a una instalada), ahora solo se quita esa copia. El servicio de búsqueda, la configuración, las contraseñas guardadas, el índice y la gestión de carpetas de la otra copia se conservan, y la otra copia sigue en ejecución.

## 0.4.0 (2026-11-14)

### Funciones nuevas

- Después de una actualización, Arke abre una vez una pestaña Novedades en tu idioma, y Configuración › Acerca de la muestra de nuevo; si se encuentra una actualización, se muestra un aviso con sus notas y la opción Descargar, el menú de la bandeja del sistema permite descargarla y Arke vuelve a comprobar si hay actualizaciones cada hora mientras sigue en ejecución
- Ctrl+K busca en todo el equipo, como Ctrl+F en esta carpeta y Ctrl+Shift+F en sus subcarpetas
- Arke ahora tiene un instalador: arke-<version>-setup.exe lo instala para tu cuenta sin aprobación de administrador (o para todos los usuarios), lo agrega al menú Inicio y a Configuración › Aplicaciones, y se actualiza mediante el instalador. (#56)

### Correcciones

- Informar de un problema también indica qué aplicación gestiona actualmente las carpetas y Win+E (Arke, el Explorador de archivos u otro programa), para averiguar por qué Win+E abre el Explorador de archivos en algunos PC (#34)
- La tarjeta de primera ejecución permanece en la esquina inferior derecha, en lugar de cubrir la barra lateral, cuando las animaciones están activadas
- Al cambiar el canal de actualización en Configuración, ahora se comprueba ese canal de inmediato, en lugar de mostrar el resultado del canal anterior hasta la siguiente comprobación.
- Win+E vuelve a abrir Arke en los PC en los que Windows ahora lo redirige directamente al Explorador de archivos: mientras Arke se ejecuta en segundo plano, captura Win+E con un hook de teclado que solo reacciona a E cuando se mantiene pulsada una tecla Windows. (#34)
- Al salir de Arke, el proceso auxiliar del menú contextual ya no permanece en ejecución otros 20 segundos, y `arke --quit` ahora espera hasta que Arke se haya cerrado.
- Cuando un antivirus impide que la nueva versión se inicie después de una actualización, Arke ahora restaura la versión anterior y avisa de ello, en lugar de dejar un exe que no puede iniciarse.
- La compilación en Linux o macOS ahora se detiene de inmediato con un mensaje claro de "Solo Windows por ahora", en lugar de un error de proc-macro. (#57)

## 0.3.0 (2026-11-13)

### Funciones nuevas

- Atrás y Adelante recorren las pestañas en el orden en que navegaste: cuando una pestaña vuelve a su primera carpeta, Atrás regresa a la pestaña de la que venías; una opción de configuración limita la navegación a la pestaña actual
- Papelera de reciclaje rápida: en las unidades locales, una carpeta se envía al instante a la Papelera de reciclaje (20,000 archivos en unos 0.25 s en lugar de 40 s) y se restaura como de costumbre; todo lo demás se deja en manos de Windows, y la función puede desactivarse en la configuración

### Correcciones

- Los botones Atrás y Adelante del ratón funcionan en cualquier lugar de la ventana, no solo sobre la lista de archivos
- Al subir o retroceder, se selecciona la carpeta de la que venías incluso cuando su nombre difiere en mayúsculas y minúsculas o cuando retrocedes más de un nivel
- Al renombrar en las vistas de iconos, el nombre vuelve a mostrarse en lugar de una fina franja vacía

## 0.2.0 (2026-11-13)

### Funciones nuevas

- Las carpetas que se abren desde otras aplicaciones se abren en una pestaña de la última ventana utilizada; una opción de configuración permite seguir abriendo ventanas nuevas
- Win+E y el icono del Explorador de archivos siguen abriendo el Explorador de archivos a menos que actives la nueva opción "Win+E y el icono del Explorador de archivos también abren Arke"

### Correcciones

- El texto largo de un cuadro de texto se desplaza para mantener visible el punto de inserción, en lugar de salirse por el borde
- El Explorador de archivos abierto desde la barra de tareas o el menú Inicio ya no se redirige a Arke mediante "Abrir carpetas en Arke"
- "Mostrar en la carpeta" desde Edge, Chrome y VS Code selecciona el elemento en lugar de bloquearse durante 20 segundos, también cuando la carpeta ya está abierta
- Al hacer clic en el icono del área de notificación, se restaura la ventana abierta en lugar de abrir otra
- Al cerrar la última pestaña, la ventana permanece en Inicio; al cerrar Inicio, se cierra la ventana
- Al desactivar "Abrir carpetas en Arke", se deshace por completo el registro de un exe de una versión publicada (arke-<version>.exe); antes, sus valores quedaban registrados como si pertenecieran a otro programa

## 0.1.1 (2026-11-12)

### Correcciones

- Cambiar el tamaño del diario de cambios de NTFS ya no falla con el código de salida 1
- Los exe de las versiones publicadas incluyen una atestación de procedencia de la compilación: compruébala con `gh attestation verify`

## 0.1.0

Primera versión pública.

- **Nunca se bloquea.** El listado, la ordenación, las miniaturas, el cálculo del tamaño de las carpetas, la búsqueda y las operaciones con archivos se ejecutan fuera del subproceso de la interfaz de usuario, por lo que los recursos compartidos de red lentos y las carpetas con 100,000 archivos no pierden fluidez.
- **Busca en todo mientras escribes**: en esta carpeta, en sus subcarpetas o en todo el equipo, a partir de un índice NTFS creado en segundos (servicio en segundo plano opcional), con filtros de tipo, tamaño y fecha y búsqueda dentro de los archivos, incluidos los documentos PDF y de Office.
- **Muchas carpetas a la vez**: pestañas verticales que puedes anclar y guardar como áreas de trabajo, vista dividida con exploración sincronizada y comparación de carpetas, carpetas autoexpansibles y un estante.
- **Vistas y vistas previas**: detalles (con carpetas que se expanden en el mismo lugar), iconos de cualquier tamaño y columnas; un panel de vista previa redimensionable y Quick Look para imágenes, PDF, Word, Excel, PowerPoint, código, Markdown y archivos comprimidos.
- **Archivos**: el motor de copia propio de Windows, con deshacer y rehacer, una cola por unidad, cambio de nombre por lotes y archivos comprimidos (zip, 7z, tar, RAR). Si falla una eliminación, se indica el nombre del archivo y del programa que lo tiene bloqueado, con la opción Reintentar, y el resto de la selección continúa.
- **Lugares**: recursos compartidos de red que fallan de inmediato, OneDrive y otras carpetas en la nube con estado de sincronización.
- **Desinstalación limpia**: acceso directo opcional en el menú Inicio; Configuración › Acerca de › Quitar Arke de este PC (o `arke --uninstall`) elimina el servicio de búsqueda, los accesos directos, las contraseñas guardadas, la lista de accesos directos, los datos de Arke y el exe.
- **Informar de un problema** oculta los nombres de tu cuenta, de la carpeta de perfil, del equipo y de los servidores (y, de forma predeterminada, los nombres de archivo), y muestra el texto exacto antes de copiarlo o guardarlo.
- Temas claro y oscuro, colores de acento, compatibilidad con lectores de pantalla, inglés, chino simplificado y chino tradicional, x64 y ARM64. Sin telemetría, un solo exe y, aparte del servicio de búsqueda opcional, ninguna escritura en el Registro salvo que actives "Abrir carpetas en Arke".

Experimental en esta versión (probado con pruebas automatizadas y servidores de prueba locales, todavía sin un uso real generalizado; se agradecen los comentarios en las incidencias):

- Apertura de carpetas en Arke en lugar del Explorador de archivos (Configuración › Inicio)
- Ubicaciones SFTP y WebDAV
- Insignias de nube para "Sincronizando" y "no sincronizado"
- Delegación de copias y movimientos en TeraCopy
- Liberación de una unidad cuando otra aplicación la expulsa
- Compilación para ARM64 (mediante compilación cruzada, aún no probada en hardware ARM real)

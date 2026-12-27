<p align="center"><img src="crates/app/assets/brand/tetra.svg" width="96" alt="Tetra"></p>

<h1 align="center">Tetra</h1>

<p align="center">Un explorador de archivos rápido y multipanel para Windows.</p>

<p align="center"><a href="https://github.com/Samek86/Tetra/releases"><img src="https://img.shields.io/badge/Descargar%20para%20Windows-0F766E?style=for-the-badge&logo=windows&logoColor=white" alt="Descargar para Windows"></a> <a href="https://samek86.github.io/Tetra/help/es/"><img src="https://img.shields.io/badge/Ayuda%20y%20gu%C3%ADa%20de%20uso-D97706?style=for-the-badge&logo=gitbook&logoColor=white" alt="Ayuda y guía de uso"></a></p>

> **Tetra es un fork de [Arke](https://github.com/Koimsurai/Arke)** de [Koimsurai](https://github.com/Koimsurai) — repositorio original: **https://github.com/Koimsurai/Arke**

Gracias al autor de Arke y a sus colaboradores por crear un explorador de archivos tan rápido y cuidado, y por publicarlo bajo AGPL-3.0. Tetra existe porque Arke existió. Los avisos de copyright de Arke, la `LICENSE` y los avisos de terceros se conservan tal cual.

<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-14343A" alt="Platform: Windows 10 | 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-14343A" alt="License: AGPL-3.0"></a>
  <img src="https://img.shields.io/badge/language-Rust-14343A" alt="Language: Rust">
  <a href="https://github.com/Samek86/Tetra/releases"><img src="https://img.shields.io/github/v/release/Samek86/Tetra?include_prereleases&label=release&color=0F766E" alt="Latest release"></a>
</p>

<p align="center"><a href="README.md">English</a> | <a href="README.ja.md">日本語</a> | <a href="README.ko.md">한국어</a> | <a href="README.zh-TW.md">繁體中文</a> | <a href="README.zh-CN.md">简体中文</a> | <a href="README.de.md">Deutsch</a> | <strong>Español</strong> | <a href="README.pt-BR.md">Português (Brasil)</a> | <a href="README.ru.md">Русский</a> | <a href="README.fr.md">Français</a> | <a href="README.th.md">ไทย</a></p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/help/es/dark.jpg">
    <img src="docs/help/es/hero.jpg" alt="Ventana principal de Tetra, cuatro paneles" width="860">
  </picture>
</p>

Tetra conserva la velocidad y el acabado de Arke, y lo convierte en una herramienta multipanel potente: hasta cuatro carpetas en una pestaña, favoritos organizados como marcadores del navegador, y las funciones que el autor echaba de menos de exploradores anteriores (Panegrid y Maguro) de vuelta.

Un solo ejecutable portable, sin instalador. Los ajustes viven en `%APPDATA%\Tetra`, así que un Arke instalado queda intacto. Las actualizaciones vienen de las versiones de este repositorio, se comprueban como máximo una vez al día y solo se instalan con una firma minisign válida de la clave integrada de Tetra.

> **Consejo: haz doble clic en un espacio vacío de la carpeta para ir a la carpeta principal.** No hace falta buscar el botón Subir: un doble clic en cualquier zona en blanco de la lista de archivos (vista Detalles o Iconos) sube un nivel. Está activado por defecto; puedes desactivarlo en Ajustes.

## Funciones

### 1. Hasta cuatro paneles en una pestaña

Divide la pestaña en 1, 2 lado a lado, 2 apilados, 2×2 o 3 paneles. Los botones **→** y **↓** a la derecha del buscador duplican el panel activo a la derecha o abajo, en tu color de acento para encontrarlos fácil. Cada panel conserva su carpeta, vista y selección.

<p align="center"><img src="docs/help/es/hero.jpg" alt="Ventana principal de Tetra, cuatro paneles" width="760"></p>

<p align="center"><img src="docs/help/es/panes.jpg" alt="Diseño de tres paneles" width="760"></p>

### 2. Favoritos como marcadores del navegador: una lista, tres sitios

Agrupa tus carpetas como realmente trabajas: Trabajo, Medios, Diseño, lo que encaje. Ordena, renombra y anida grupos libremente. Hay exactamente una lista de favoritos: añade desde una pestaña, un panel, la ventana de Ctrl+D o arrastrando, y aterriza en el mismo sitio en todas partes.

Pon la barra de favoritos donde te convenga: arriba como fichas, o como árbol a la izquierda o a la derecha. Cámbiala en Ajustes o desde el menú del engranaje. El árbol lateral muestra Acceso rápido, Este equipo, Red y tus grupos; arrastra su borde para cambiar el ancho (doble clic restablece) y contrae los grupos que no necesites ahora. Al pasar el puntero sobre un favorito se muestra su ruta completa.

<p align="center"><img src="docs/help/es/favorites-top.jpg" alt="Barra de favoritos arriba" width="760"></p>

<p align="center"><img src="docs/help/es/favorites-left.jpg" alt="Árbol de favoritos a la izquierda" width="760"></p>

<p align="center"><img src="docs/help/es/favorites-right.jpg" alt="Árbol de favoritos a la derecha" width="760"></p>

Este equipo incluye Escritorio, Descargas, Documentos, Imágenes, Música y Vídeos. ¿No usas algunos? Clic derecho para ocultarlos; los sitios ocultos quedan atenuados en la gestión de favoritos, donde un clic derecho los recupera.

El inicio de pestaña nueva muestra los mismos favoritos como secciones por grupo: primero los elementos sin grupo, luego cada grupo bajo su nombre, y los grupos contraídos solo como título. Los archivos también funcionan como favoritos, no solo las carpetas.

<p align="center"><img src="docs/help/es/favorites-home.jpg" alt="Inicio de pestaña nueva con grupos de favoritos" width="760"></p>

### 3. Añade a favoritos con Ctrl+D

Pulsa **Ctrl+D** y una pequeña ventana pide un nombre y un grupo, igual que guardar un marcador en Chrome. Intro confirma, Esc cancela. ¿Ya es favorito? La misma ventana lo mueve a otro grupo o lo quita.

<p align="center"><img src="docs/help/es/favorite-popup.jpg" alt="Ventana para añadir a favoritos" width="760"></p>

### 4. Pestañas verticales, o horizontales

Las pestañas van por el borde izquierdo de forma predeterminada, donde los nombres de carpeta se siguen leyendo abras las que abras. Una pestaña en color de acento marca dónde estás; el resto se mantiene discreto.

<p align="center"><img src="docs/help/es/photos.jpg" alt="Pestañas verticales y muro de fotos" width="760"></p>

¿Prefieres el diseño clásico? Cambia en Ajustes a pestañas horizontales arriba: colores, bloqueo y divisiones funcionan exactamente igual.

<p align="center"><img src="docs/help/es/tabs-horizontal.jpg" alt="Pestañas horizontales arriba" width="760"></p>

### 5. Colores y bloqueo de pestañas

Haz clic derecho en una pestaña para darle uno de ocho colores, y las pestañas en las que vives destacarán de un vistazo. El mismo menú bloquea una pestaña: una pestaña bloqueada se salva de Ctrl+W, Cerrar otras pestañas y Cerrar todas las pestañas. Los colores y bloqueos se guardan con la sesión.

<p align="center"><img src="docs/help/es/tab-colors.jpg" alt="Pestañas con color y bloqueadas" width="760"></p>

### 6. Un árbol de carpetas que te sigue

Pulsa **Ctrl+Shift+E** (o usa el menú del engranaje) para mostrar un árbol de carpetas junto a las pestañas. Solo hay un árbol, y sigue al panel activo: cambia de panel y se reexpande a esa carpeta. Haz clic en una carpeta del árbol y el panel activo va allí. Desactivado de forma predeterminada.

<p align="center"><img src="docs/help/es/tree.jpg" alt="Panel de árbol de carpetas" width="760"></p>

### 7. Cesta de archivos

Recoge archivos de cualquier sitio en una cesta pequeña siempre visible, y luego cópialos o muévelos juntos a cualquier panel. Arrastra archivos sobre la ventana de la cesta, o añade la selección actual desde el menú. La cesta se mantiene sobre las demás ventanas mientras trabajas.

<p align="center"><img src="docs/help/es/basket.jpg" alt="Cesta de archivos" width="760"></p>

### 8. Comparación de carpetas

Pulsa **Ctrl+Shift+D** para comparar dos carpetas lado a lado. Los archivos se marcan como Más nuevo, Más antiguo o Solo aquí, y el pie cuenta lo que difiere para que puedas seleccionar y sincronizar de una vez.

<p align="center"><img src="docs/help/es/compare.jpg" alt="Comparación de carpetas" width="760"></p>

### 9. Hecho para la velocidad, sobre Arke

Tetra está escrito en Rust sobre Arke, un explorador GPUI rápido con su propio servicio de índice para búsqueda instantánea y vistas previas Quick Look. La velocidad es de Arke; los cuatro paneles, los grupos de favoritos, el árbol y la cesta son lo que añade Tetra.

### 10. Tema oscuro y tu color de acento

Temas claro y oscuro con el acento verde azulado de Tetra (`#0F766E` claro / `#2DD4BF` oscuro), o elige tu propio color de acento y los botones de división, la selección y los resaltados lo seguirán.

<p align="center"><img src="docs/help/es/dark.jpg" alt="Tema oscuro" width="760"></p>

### 11. Configurado en segundos, en 11 idiomas

El primer arranque pregunta unas cosas: de qué explorador vienes, apariencia, apertura de carpetas, importación de acceso rápido, y muestra lo que añade Tetra. Elige tu idioma ahí mismo; toda la interfaz cambia al instante.

<p align="center"><img src="docs/help/es/onboarding.jpg" alt="Pantalla de bienvenida" width="760"></p>

<sub>Capturas tomadas desde el propio Tetra con una biblioteca de demostración.</sub>

## Descargar

Consigue la última versión en [GitHub Releases](https://github.com/Samek86/Tetra/releases). Tetra es un solo ejecutable, `Tetra.exe`: no requiere instalador. El exe aún no está firmado con Authenticode, así que Windows SmartScreen puede avisar en el primer arranque.

## Atajos de teclado

| Tecla | Acción |
| --- | --- |
| Doble clic en un espacio vacío | Ir a la carpeta principal |
| `Ctrl+D` | Añadir a favoritos (ventana de nombre + grupo) |
| `Ctrl+Shift+E` | Mostrar / ocultar el árbol de carpetas |
| `Ctrl+Shift+D` | Comparar carpetas |
| `Ctrl+T` | Pestaña nueva |
| `Ctrl+W` | Cerrar pestaña |
| `Ctrl+Shift+T` | Reabrir pestaña cerrada |
| `Ctrl+Shift+A` | Buscar pestañas abiertas y cerradas recientemente |
| `Ctrl+Shift+P` | Paleta de comandos |
| `Ctrl+L` | Editar ruta |
| `Ctrl+F` | Filtrar / buscar en esta carpeta |
| `Ctrl+Shift+F` | Buscar en esta carpeta y subcarpetas |
| `Ctrl+K` | Buscar en este equipo |
| `Space` | Vista previa Quick Look |
| `F2` | Renombrar |
| `Ctrl+Shift+N` | Carpeta nueva |
| `Ctrl+Shift+C` | Copiar ruta |
| `Ctrl+Shift+B` | Mostrar / ocultar la barra de favoritos |
| `Ctrl+Shift+O` | Gestionar favoritos |
| `Alt+C / Alt+M` | Copiar / mover al otro panel |
| `Ctrl+,` | Ajustes |

La lista completa está en [docs/keyboard.md](docs/keyboard.md). Todos los atajos se pueden cambiar en Ajustes.

## Compilar desde el código fuente

Tetra solo compila para Windows. Necesitas Windows 10 u 11, las herramientas de compilación MSVC y rustup.

```bash
cargo tetra                    # run (alias for cargo run --bin tetra)
cargo nextest run --workspace  # tests
```

En otro sistema operativo, el crate de la app se niega a compilar salvo que `ARKE_UNPORTED=1` esté definido. Ese interruptor solo comprueba que el código compartido compila; no es una versión funcional para Linux o macOS.

## Licencia

[AGPL-3.0](LICENSE), igual que Arke. Tetra es un fork personal mantenido en [https://github.com/Samek86/Tetra](https://github.com/Samek86/Tetra). Upstream: [https://github.com/Koimsurai/Arke](https://github.com/Koimsurai/Arke).

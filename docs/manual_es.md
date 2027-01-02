# PanoStitch: manual de usuario

*Otros idiomas: [English](manual_en.md) · [Česky](manual_cs.md) · [Deutsch](manual_de.md) · [Français](manual_fr.md) · [Polski](manual_pl.md)*

PanoStitch es un programa de escritorio para la fotografía de paisaje y de
cielo nocturno, con cuatro pestañas: une fotos solapadas en una panorámica,
apila imágenes de estrellas en un cielo con poco ruido o en trazas estelares,
termina una imagen (recorte, estirado, colores, ruido) y crea vídeos timelapse.
Lee JPEG, TIFF, PNG, RAW de cámara, FITS y XISF. Cada paso se ejecuta solo al
pulsar su botón, y cada resultado se puede revisar y corregir antes de seguir.

**¿Es nuevo?** Lea [Primeros pasos](#1-primeros-pasos) y luego los capítulos de
la pestaña que necesite. En el programa, **F1** abre el capítulo de la pestaña
en la que está.

Los controles aparecen en este manual **en negrita**, tal como los ve en la
pantalla en español. El idioma de la ventana se cambia arriba a la derecha;
este manual también está dentro del programa, en **? Ayuda** (F1).

---

## Índice

**El programa**

1. [Primeros pasos](#1-primeros-pasos)

**Unión de panorámicas**

2. [La pestaña Panorámica](#2-la-pestaña-panorámica)
3. [Inicio rápido](#3-inicio-rápido)
4. [Paso a paso](#4-paso-a-paso)
5. [Moverse por la vista](#5-moverse-por-la-vista)
6. [Proyecciones](#6-proyecciones)
7. [Consejos para buenas panorámicas](#7-consejos-para-buenas-panorámicas)

**Las otras pestañas**

8. [Apilado de estrellas](#8-apilado-de-estrellas)
9. [Posprocesado](#9-posprocesado)
10. [Timelapse](#10-timelapse)

**Para todas las pestañas**

11. [Archivos RAW](#11-archivos-raw)
12. [Archivos FITS (astronomía)](#12-archivos-fits-astronomía)
13. [Guardar](#13-guardar)
14. [Solución de problemas](#14-solución-de-problemas)
15. [Uso sin la ventana](#15-uso-sin-la-ventana)
16. [Archivos](#16-archivos)
17. [Preguntas frecuentes](#17-preguntas-frecuentes)

---

## 1. Primeros pasos

### 1.1 Requisitos

- **No hay nada que instalar.** El programa es un solo archivo, `panostitch`
  (`panostitch.exe` en Windows, `PanoStitch.app` en macOS), más `panocli`, que hace lo mismo desde la
  línea de comandos sin ventana (ver
  [Uso sin la ventana](#15-uso-sin-la-ventana)). En Linux necesita un controlador gráfico con OpenGL y
  X11 o Wayland, como tiene cualquier escritorio.
- **Los archivos RAW de cámara** no necesitan nada más: lleva un decodificador
  RAW integrado. También se usan `dcraw_emu` de LibRaw, RawTherapee, darktable
  o dcraw si los tiene instalados (ver [Archivos RAW](#11-archivos-raw)).
- **Los archivos FITS y XISF** no necesitan nada más.
- **Los diálogos de archivos** no necesitan nada en Windows ni macOS. En Linux
  usan `zenity`, `kdialog` o `yad`, el que esté instalado (casi todos los
  escritorios tienen uno). Sin ninguno, escriba las rutas en el campo de ruta.

Para compilar el programa desde el código fuente necesita Rust
(<https://rustup.rs>): `cargo build --release` crea
`target/release/panostitch`, `target/release/panocli` y
`target/release/panostack`.

### 1.2 Iniciar el programa

Haga doble clic en `panostitch`, o inícielo desde una terminal:

```
panostitch
```

**En macOS** el programa es `PanoStitch.app`, para Mac con Apple Silicon y con
Intel (puede arrastrarlo a Aplicaciones). No está firmado por Apple, así que
macOS rechaza el primer inicio: abra **Ajustes del Sistema → Privacidad y
seguridad** y haga clic en **Abrir igualmente** (en macOS 14 y anteriores,
clic derecho en la app y **Abrir**). O, una sola vez, en Terminal:
`xattr -dr com.apple.quarantine` seguido de la carpeta descomprimida. Desde
una terminal, inicie `PanoStitch.app/Contents/MacOS/panostitch`.

También puede indicar fotos o un archivo de proyecto para abrirlos al momento:

```
panostitch ~/Imágenes/pano/*.NEF
panostitch mi_pano.ppr
panostitch noche.stackproj          # se abre en la pestaña Apilado de estrellas
panostitch noche.tlproj             # se abre en la pestaña Timelapse
```

- La ventana se abre en uno o dos segundos. Si no aparece, inicie el programa
  desde un terminal: allí se muestran los mensajes de error.
- Los trabajos largos usan como mucho el 85 % de los núcleos del procesador y
  dejan libre el 15 % de la memoria, así el ordenador sigue usable. Las fotos
  se cargan tantas a la vez como permite la memoria libre: un ordenador con
  poca memoria carga menos a la vez en lugar de quedarse sin ella.

**El primer inicio** abre la **ventana de bienvenida**: elija el idioma (inglés
si no elige otro), el aspecto (oscuro o claro, moderno o clásico) y qué
fotografía: **☀ Fotos de día** o el **★ Cielo nocturno**. Después muestra las
pestañas y cómo empezar. Si desmarca **Mostrar al iniciar**, no vuelve a salir;
**Recorrido ▾** arriba a la derecha la abre cuando quiera. Cada pestaña tiene
además un **recorrido breve**, que aparece la primera vez que abre la pestaña
(se puede desactivar en él) y desde **Recorrido ▾ → Esta pestaña**.

### 1.3 Las cuatro pestañas

| Pestaña | Qué hace | Capítulos |
|---|---|---|
| **Unión de panorámicas** | Une fotos solapadas en una panorámica o un mosaico: paisajes, ciudades, interiores, panorámicas de la Vía Láctea hasta el cenit, mosaicos de telescopio. | [2–7](#2-la-pestaña-panorámica) |
| **Apilado de estrellas (paisaje / trazas)** | Apila muchas exposiciones desde un trípode o un telescopio: un cielo con poco ruido sobre un paisaje nítido, trazas estelares, imágenes de cielo profundo. Visible en modo Noche. | [8](#8-apilado-de-estrellas) |
| **Posprocesado** | Los últimos pasos sobre cualquier imagen: girar y recortar, estirar datos lineales, balance de blancos, luz, curvas, color, ruido, cielo y primer plano por separado, guardar al tamaño que quiera. | [9](#9-posprocesado) |
| **Timelapse** | Crea un vídeo a partir de una serie de fotogramas: un mismo aspecto para todos, antiparpadeo y un movimiento de cámara suave. | [10](#10-timelapse) |

Las pestañas se pasan el trabajo: un apilado va al Posprocesado (**✎ Usar en
Posprocesado**) o a una panorámica como un panel (**⇄ Usar en la unión de
panorámicas**); una panorámica guardada va al Posprocesado (**✎ Posprocesar**);
y el aspecto del Posprocesado puede ser el punto de partida de cada fotograma
del timelapse.

### 1.4 La barra superior

| Control | Qué hace |
|---|---|
| **☀ Día / ★ Noche** | **Día** muestra solo lo que necesitan las fotos diurnas (paisajes, ciudades, interiores, timelapses de día) y oculta las herramientas para el cielo nocturno: la pestaña Apilado de estrellas, la astrometría (plate solving) y la cuadrícula celeste, los modos de visualización, el estirado de datos lineales, el fondo neutro, la reducción de estrellas, FITS / XISF y el guardado lineal. **Noche** lo muestra todo. Ocultar no cambia ningún ajuste: lo oculto sigue funcionando como estaba, y una línea bajo los controles lista esos ajustes en uso (**★ Mostrar (Noche)** cambia de modo). Las fotos del cielo nocturno abiertas en modo Día ofrecen cambiar; abrir un proyecto de apilado pasa a Noche. También se oculta **Degradados por foto**, y las fotos JPEG y de móvil reciben **Exposición automática** en su primera vista previa (desmarque **en la primera vista previa** al lado para dejarlas como se tomaron). |
| **Simple** | Omite los controles avanzados. Sin él, cada paso tiene una sección plegada **Avanzado ▸** con los ajustes que rara vez se necesitan: la lectura de RAW y los parámetros de emparejado (Panorámica), las opciones de apilado aparte de composición y región del cielo, el recorte en números y las curvas (Posprocesado), el movimiento de cámara (Timelapse). Los valores ocultos siguen valiendo. En la pestaña Panorama también omite los grupos de preedición, **✐ Máscaras de imagen**, **Restablecer desplazamientos**, **Degradados por foto** y **Focal (× auto)** (cada uno vuelve mientras se usa), y en modo Noche estira por sí solo la primera vista previa. |
| **Apariencia ▾** | **☼ Claro**, **☾ Oscuro** o **● Noche roja**: todo en tonos de rojo sobre negro, también las imágenes, para que la vista siga adaptada a la oscuridad al trabajar fuera de noche (solo en pantalla: los archivos guardados no cambian; una imagen muestra su canal rojo). **◆ Moderno**: controles más redondeados y espaciosos. **Color de acento**: el color de los botones, la selección y los carriles de los deslizadores, 8 a elegir (el azul es la apariencia de antes); el fondo sigue claro u oscuro. **Colores de las marcas**: el color de la línea del horizonte, los puntos clave y estrellas, los puntos emparejados, la foto seleccionada, el marco de recorte, la cuadrícula celeste y las estelas de satélites, 8 a elegir para cada uno: 5 claros para el cielo nocturno, 3 oscuros para imágenes claras o sobreexpuestas (una línea verde se ve mal sobre una aurora verde o hierba); **↺ Como estaban** los restablece. **Tamaño del texto**: el texto, los botones y todo lo demás de la ventana, del 80 al 200 %, también con **Ctrl** y **+** o **−** (**Ctrl+0**: vuelve al 100 %). Cuando la barra superior ya no cabe, ocupa dos filas. **Secciones visibles**: oculte las secciones que no use (véase [Trabajar con comodidad](#15-trabajar-con-comodidad)). |
| **Recorrido ▾** | El recorrido breve de la pestaña mostrada y la ventana de bienvenida. |
| **Idioma** | Inglés, checo, alemán, español, francés o polaco; cambia al instante. El registro del proceso de apilado sigue en inglés. |
| **? Ayuda** (F1) | Este manual, con índice, búsqueda, enlaces y Atrás. F1 abre el capítulo de la pestaña mostrada. |
| **Proyectos recientes** | Los últimos proyectos abiertos o guardados, de todo tipo; un clic abre uno en su pestaña. |

Las elecciones se guardan en `ui.toml` en la carpeta de ajustes:
`~/.config/panostitch` en Linux, `~/Library/Application Support/panostitch` en
macOS, `%APPDATA%\panostitch` en Windows.

### 1.5 Trabajar con comodidad

- **Escribir valores:** cada deslizador tiene una casilla numérica al lado.
  Haga clic en ella, escriba un valor y pulse **Intro**. Un **doble clic** en un deslizador lo devuelve a su valor por defecto.
- **Ocultar secciones:** haga clic derecho en el título de una sección (p. ej.
  *Curvas* u *Ojo de pez*) y elija **Ocultar esta sección**. Una línea al final de
  la columna indica lo que está oculto, con **Mostrar** al lado; en **Apariencia ▾ →
  Secciones visibles** están todas. Las secciones ocultas siguen funcionando tal
  como se ajustaron (• = hay algo ajustado en ellas). Los pasos numerados del
  panorama, los pasos del apilado de estrellas y los cuadros de guardado siempre se
  quedan.
- **Arrastrar y soltar:** suelte imágenes o una carpeta sobre la ventana para
  añadirlas a la pestaña mostrada (el Posprocesado abre la primera imagen). Un
  archivo de proyecto soltado se abre en su pestaña.
- **Se recuerda entre sesiones:** la pestaña en la que estaba, los ajustes de
  apilado, los ajustes de vídeo del timelapse y los ajustes RAW de la unión de
  panorámicas. Los archivos, las máscaras y los aspectos no; eso lo guarda un
  archivo de proyecto.
- Los diálogos de archivos empiezan en la última carpeta usada. Tras guardar,
  **Mostrar en la carpeta** la abre en el gestor de archivos.
- **Cerrar la ventana** pregunta antes si hay un trabajo en marcha o algo sin
  guardar en un archivo de proyecto.

---

## 2. La pestaña Panorámica

```
┌──────────────────────┬──────────────────────────────────────┬─────────────────────┐
│ [Abrir…] [Guardar…]  │ [Imagen + puntos] [Coincidencias]    │ 3 · Proyección      │
│ Imágenes             │ [Panorámica] [Ajustar]               │  proyección, Focal, │
│  Añadir Quitar ▲▼    │ Vista, Recortar, Deshacer            │  Yaw, Pitch, Roll   │
│  casilla de ruta     │                                      │ 4 · Componer        │
│  lista de imágenes   │                                      │  fusión, exposición,│
│  Referencia,Preajuste│            vista principal           │  exposición auto.,  │
│  Avanzado ▸ (RAW)    │                                      │  igualar, recorte,  │
│ 1 · Puntos clave     │                                      │  ← ↑ ↓ →            │
│ 2 · Emparejado       │                                      │ 5 · Estirado (Noche)│
│  Avanzado ▸, Par     │                                      │ formato, tamaño     │
│                      │ línea de estado (en rojo)            │ vista previa,guardar│
└──────────────────────┴──────────────────────────────────────┴─────────────────────┘
```

- **Columna izquierda:** abrir y guardar proyectos, las imágenes, la imagen de
  **Referencia** y un **Preajuste**, luego el paso 1 (puntos clave) y el paso 2
  (emparejado). La lectura de RAW (**RAW con**, **RAW a medio tamaño**) y los
  parámetros de emparejado están en **Avanzado ▸**.
- **Centro:** la vista (**Imagen + puntos clave**, **Coincidencias del par**,
  **Panorámica**) con **superposiciones**, **✂ Recortar**, **✐ Máscaras de
  imagen**, deshacer (**↶**) y rehacer (**↷**). **Mostrar ▾** contiene lo que se
  dibuja sobre la imagen (**▦ Cuadrícula**, **⊕ Cuadrícula celeste** y lo que
  muestra) y los botones de zoom.
- **Columna derecha:** el paso 3 (proyección), el paso 4 (componer), el paso 5
  (estirado; en modo Noche) y el tamaño del archivo. Debajo, el **recuadro de
  guardado** está siempre visible: el formato, una frase sobre lo que tendrá el
  archivo con su tamaño en píxeles, **◐ Vista previa** y **⬇ Guardar
  panorámica…**.
- **Línea de estado roja** (bajo la vista): qué está haciendo el programa,
  resultados y mensajes de error.

**▶ Ejecutar todos los pasos** hace los pasos 1 y 2 y la vista previa de una
vez; los pasos numerados sirven para revisar y corregir cada parte. En modo
**Día** se ocultan el estirado, los modos de visualización, la astrometría y la
cuadrícula celeste, y no se ofrecen FITS / XISF; **Simple** omite además las
secciones **Avanzado ▸**.

---

## 3. Inicio rápido

**Panorámica fotográfica:**

1. Deje activado **RAW a medio tamaño** (columna izquierda, **Avanzado ▸**). Es más rápido y basta para revisar el
   resultado.
2. Elija un **Preajuste** acorde a su tema (ver [Preajustes](#40-preajustes)).
3. Escriba la carpeta de sus fotos en el campo de ruta y pulse **Intro**, o haga
   clic en **Añadir…** y seleccione las fotos. **El orden no importa.**
4. Haga clic en **Ejecutar todos los pasos** y espere a que la línea de estado
   diga *Hecho*.
5. Elija una **proyección** a la derecha: **cilíndrica** para una sola fila,
   **esférica** para varias filas o lo que llegue muy arriba o abajo. Haga clic
   en **Exposición automática** si queda muy oscura, y ajuste **Cabeceo (°)** si
   el horizonte se curva. Haga clic en **Recorte automático** para quitar los
   bordes irregulares.
6. Haga clic en **⬇ Guardar panorámica…**. Haga clic en **⬇ Guardar proyecto…**
   si quiere volver a ella más tarde.

**Mosaico de cielo profundo a partir de archivos FITS:**

1. Elija el preajuste **mosaico de cielo profundo**.
2. Cargue las teselas FITS (apiladas o tomas sueltas). Se estiran
   automáticamente para verlas.
3. Haga clic en **Ejecutar todos los pasos** y luego en **Estirado automático**
   para ajustar el estirado a todo el mosaico, y retóquelo si quiere.
4. Guarde como **`.fits`** para conservar los datos lineales para procesar
   después, o como **`.tif`** para obtener la imagen estirada que ve.

---

## 4. Paso a paso

**Escribir valores:** cada deslizador tiene un campo numérico al lado. Haga
clic en el campo, escriba un valor y pulse **Intro**. El valor se ajusta al
paso y al rango del deslizador.

### 4.0 Preajustes

El menú **Preajuste** (columna izquierda, bajo **Referencia**) fija de una vez todos
los ajustes de emparejado y composición para un tipo de tema. Cada valor se
puede cambiar después.

| Preajuste | Para | Ajustes principales |
|---|---|---|
| **paisaje de día** | panorámicas diurnas, cámara girada en el sitio | poca reducción de ruido, homografía, cilíndrica |
| **a mano / móvil / interiores** | fotos a mano (móvil, cámara sin trípode), interiores, cosas cercanas | más esquinas, emparejado más tolerante que admite los pequeños desplazamientos de la mano, homografía, cilíndrica |
| **astro / paisaje nocturno** | cielos nocturnos, Vía Láctea sobre un paisaje | mucha reducción de ruido, emparejado más tolerante, esférica, umbral de esquinas más alto (menos esquinas falsas en el ruido). Brillo: **Exposición automática** o **Exposición (EV)**; los ajustes predefinidos no lo cambian |
| **mosaico de cielo profundo** | mosaicos de campos estelares con telescopio, p. ej. FITS | poca reducción de ruido (las estrellas son diminutas), modelo de semejanza (desplazamiento + rotación de campo), sin refinado, rectilínea; use **Estirado automático** |
| **macro / microscopio** | un portaobjetos o una plataforma movidos bajo una cámara fija | modelo de traslación (las tomas solo se desplazan), sin refinado, rectilínea |
| **escaneo / documento plano** | mapas, cuadros, documentos fotografiados por partes | modelo afín, sin refinado, rectilínea |

Las fotos en vertical se enderezan según su etiqueta de orientación (JPEG, TIFF y PNG de móviles y cámaras, y también los RAW), como las muestran otros programas.

### 4.1 Imágenes

**RAW con** y **RAW a medio tamaño** están en **Avanzado ▸**, en la columna izquierda.

| Control | Qué hace |
|---|---|
| **Añadir…** | Abre un diálogo de archivos. Puede seleccionar varios archivos (Ctrl/Mayús-clic). |
| **Campo de ruta** | Escriba la ruta de un archivo o de una **carpeta** y pulse Intro. Una carpeta carga todas sus imágenes, ordenadas por nombre. Los archivos llamados `panorama…` (resultados anteriores) se omiten. |
| **Lista de imágenes** | Haga clic en una imagen para seleccionarla y mostrarla. **Ctrl-clic** añade o quita una imagen de la selección, **Mayús-clic** selecciona un rango y **Ctrl+A** (con el ratón sobre la lista) selecciona todas. Desplácese con la rueda del ratón. |
| **Quitar** | Quita las imágenes seleccionadas. La tecla **Supr** hace lo mismo con el ratón sobre la lista. |
| **Vaciar todo** | Quita todas las imágenes. |
| **▲ / ▼** | Mueve las imágenes seleccionadas arriba o abajo en la lista. Solo los modos de pares *secuencial* y *rejilla* dependen del orden. |
| **Referencia** | La imagen alrededor de la cual se colocan las demás; queda sin deformar. **auto (centro)** elige la imagen del centro del grupo, que suele dar el resultado más uniforme. |
| **RAW con** | Qué conversor RAW usar; ver [Archivos RAW](#11-archivos-raw). Se aplica a las imágenes que se añadan después. |
| **RAW a medio tamaño** | Decodifica los RAW y los FITS de cámaras a color a media resolución: unas 4× más rápido y ¼ de la memoria. Se aplica a las imágenes que se añadan después. Los RAW se vuelven a leer a tamaño completo cuando guarda con un **Tamaño de salida** superior al 50 %. |
| **Ignorar la orientación EXIF** | Carga las fotos tal como las grabó el sensor de la cámara, sin girarlas según su etiqueta de orientación: para fotos con etiquetas erróneas o mezcladas (p. ej. tomadas mirando recto arriba o abajo). Se aplica a las imágenes añadidas después; un proyecto guarda la elección. |

La lista marca cada entrada:

| Marca | Significado |
|---|---|
| línea azul | seleccionada; la más oscura es la imagen actual (para ver, brillo y mover) |
| `R` | imagen de referencia |
| `4345kp` | número de puntos clave encontrados |
| `SIN ENLAZAR` | la imagen no se pudo conectar a la panorámica (ver [4.3](#43-paso-2-emparejado)) |

Los resultados del emparejado se conservan al reordenar imágenes o quitar
otras, así que no hay que volver a emparejar.

**Preedición de fotos** (una sección bajo la lista de imágenes) corrige las fotos
antes de unirlas, como lo haría un revelador RAW: las tomas muy oscuras o
desiguales se emparejan y funden mejor si primero se aclaran y limpian (como con
Sequator, donde editar antes las tomas en Lightroom solía ayudar). Las
correcciones se aplican a todas las fotos o a grupos de fotos con ajustes propios.

| Control | Qué hace |
|---|---|
| **Editar** | Las fotos que ajustan los controles de abajo: **Todas las fotos** (en cuanto hay grupos, **Otras fotos**: las que no están en ningún grupo) o un grupo. **Seleccionar sus fotos** las selecciona en la lista. |
| **✚ Grupo desde la selección** | Un grupo nuevo con las fotos seleccionadas en la lista. Una foto está como mucho en un grupo. |
| **Grupos por filas** | Un grupo por cada fila del panorama, desde arriba, según hacia dónde apuntan las fotos emparejadas (empareje primero). Así las filas cerca del horizonte pueden tener otra exposición o balance de blancos que la fila del cénit. |
| **Eliminar grupo** | Sus fotos vuelven con las demás. |
| **Exposición (EV)** | Más clara o más oscura, en pasos (sobre luz lineal). |
| **Temperatura**, **Matiz** | Balance de blancos, como en Posprocesado (en kelvin con la casilla **K**). |
| **Quitar los píxeles calientes** | (Modo noche) Quita los píxeles calientes del sensor: los píxeles que destacan en el mismo sitio en al menos la mitad de las fotos. Las estrellas se mueven entre las fotos de un panorama, así que no se toman por píxeles calientes. Para todas las fotos; necesita tres o más fotos del mismo tamaño y orientación. |
| **Aplicar a N foto(s)** | Preedita las fotos cuya preedición cambió. Un cambio solo de exposición o balance de blancos se hace sobre las fotos en memoria (rápido); activar o desactivar los píxeles calientes vuelve a leer las fotos. Los puntos y los emparejamientos se mantienen. |

Mientras la sección está abierta, la foto seleccionada muestra la preedición
antes de aplicarla (a tamaño de pantalla). Las fotos añadidas después, un
proyecto abierto y los archivos RAW releídos a tamaño completo para guardar
reciben también sus preediciones; un proyecto guarda los grupos. Donde una
preedición cambia la exposición o el balance de blancos de una foto, su
corrección de brillo empieza de nuevo: vuelva a pulsar **◌ Viñeteo** si lo usó.

**Estelas de satélites y aviones** (modo noche, una sección bajo Preedición de
fotos) cubre las estelas de satélites, aviones y meteoros con el cielo de al
lado, conservando el ruido y sin las estrellas. Donde otra foto muestra el
mismo lugar, el panorama lo toma de ella, con las estrellas reales.

| Control | Qué hace |
|---|---|
| **Buscar estelas** | Busca en cada foto líneas rectas más claras que el cielo (unas décimas de segundo por foto). Cada tramo corto de una línea se compara con el cielo junto a él, así que las estrellas, las copas de los árboles y la Vía Láctea no se toman por estelas; un trazo corto además debe ser uniformemente brillante a lo largo, a diferencia de dos o tres estrellas en fila. El paisaje, los árboles y el horizonte quedan fuera. Las estelas muy débiles pueden escaparse: dibújelas. Las estelas encontradas quedan activadas. |
| La lista | Cada estela: su foto y su longitud. La casilla la activa o desactiva; un clic en el nombre muestra la foto; **✖** la elimina. **Activar todo**, **Desactivar todo** para todas. **Ver corregida** muestra la foto elegida sin las marcas, con las estelas activadas repintadas: la foto tal como entra en el panorama. |
| **✎ Dibujar una estela** | Para una estela que la búsqueda no encontró: arrastre a lo largo de ella en la foto seleccionada de la vista Imagen. **Ancho (px)** fija lo ancha que es la banda que cubre. |

La vista Imagen muestra las estelas de la foto mientras la sección está abierta
(verde: activada; desactivada: una línea fina a cada lado, la estela misma queda libre) sobre la foto tal como se leyó, así que una estela activada se ve bajo su marca translúcida: lo que se va a cubrir. **Ver corregida** muestra el resultado. Un proyecto guarda las estelas; al
guardar a tamaño completo se cubren también en las fotos a tamaño completo.

### 4.2 Paso 1: puntos clave

Los puntos clave son lugares característicos, como esquinas, bordes y
estrellas, que se pueden reconocer en dos imágenes solapadas.

Los deslizadores están en **Avanzado** (rara vez necesarios: los ajustes predefinidos los fijan).

| Deslizador | Por defecto | Significado |
|---|---|---|
| **Tamaño de detección (px)** | 2000 | La imagen se reduce a este tamaño (lado mayor) antes de buscar. Más grande es más preciso pero más lento. |
| **Puntos clave máx.** | 5000 | Límite por imagen. Los puntos se reparten por toda la imagen. |
| **Umbral de esquinas** | 0.001 | Fuerza mínima de una esquina. Más bajo encuentra esquinas más débiles (útil para cielo o niebla); más alto deja solo las fuertes. |
| **Reducir ruido (σ px)** | 1.5 | Difumina el ruido del sensor antes de buscar. Súbalo (2–3) para **tomas nocturnas** o fotos ruidosas de ISO alto; bájelo (0,5–1) para campos de estrellas y fotos diurnas limpias con detalle fino. |

Haga clic en **Detectar puntos clave**. La vista muestra la imagen actual con
los puntos como **círculos amarillos**. Deben repartirse por las partes de la
imagen que se solapan con otras. Solo se vuelven a procesar las imágenes cuyos
ajustes cambiaron. Las imágenes oscuras y lineales (tomas nocturnas, FITS) se
manejan bien: la detección ajusta el contraste internamente.

### 4.3 Paso 2: emparejado

El emparejado encuentra los mismos puntos clave en dos imágenes. Después
**RANSAC** conserva solo las coincidencias que encajan en un único modelo
geométrico (los *inliers*).

**Qué pares se prueban (menú Pares):**

| Pares | Úselo cuando |
|---|---|
| **todos los pares** | Por defecto. Cada imagen se prueba con todas las demás, así que **el orden no importa** y varias filas funcionan solas. Tarda más con muchas imágenes (74 fotos ≈ 35 s). |
| **secuencial** | Una fila, imágenes en orden de toma. Cada imagen se empareja solo con la siguiente de la lista. Lo más rápido. |
| **rejilla** | Varias filas en un orden conocido: **Columnas de la rejilla** imágenes por fila, fila tras fila. Se prueban los vecinos a la derecha, debajo y en diagonal. Active **serpiente** si cada segunda fila se tomó en sentido contrario. |

**Ajustes:**

| Control | Por defecto | Significado |
|---|---|---|
| **Columnas de la rejilla** | 5 | Imágenes por fila (solo modo rejilla). |
| **Prueba de razón** | 0.8 | Cuánto mejor debe ser la mejor coincidencia que la segunda. Más bajo es más estricto (menos coincidencias, más fiables); más alto da más coincidencias. |
| **Distancia máx.** | 0.35 | Cuánto pueden diferir dos puntos clave y aun así coincidir. |
| **Tol. RANSAC (px)** | 5.0 | A qué distancia (en píxeles) puede estar una coincidencia del modelo y seguir contando como inlier. |
| **Inliers mín.** | 20 | Mínimo de inliers para que un par cuente como solape real. |
| **Modelo** | homografía | Cómo se proyecta una imagen sobre otra, ver abajo. |
| **refinar** | activado | Refinado global, ver abajo. |
| **plate solving de las fotos del cielo** | activado | Encuentra las fotos del cielo en un catálogo estelar, ver abajo. |
| **Distorsión del objetivo** | Barril / cojín (k1) | Qué ajusta el refinado de la distorsión del objetivo, ver abajo. |
| **cada imagen su propia distorsión** | desactivado | Cada foto tiene su propia distorsión del objetivo, ver abajo. |

**Cuándo un par cuenta como solape real:** necesita al menos *Inliers mín.*
inliers, una clara mayoría de sus coincidencias debe concordar y la
transformación debe ser plausible (no debe plegar ni estirar exageradamente la
imagen). Así se filtran coincidencias falsas entre imágenes que en realidad no
se solapan.

**Modelos:**

| Modelo | Úselo cuando |
|---|---|
| **homografía** | Panorámicas normales: cámara girada en el sitio. Por defecto. |
| **afín** | Escaneos, o fotos de un objeto plano desde lejos. |
| **semejanza** | Solo desplazar, girar y escalar uniformemente, p. ej. mosaicos de telescopio con rotación de campo. Estable con pocas coincidencias. |
| **traslación** | Solo desplazar, p. ej. un escáner o la plataforma de un microscopio. Lo más robusto, lo menos flexible. |

**Colocación y refinado global (refinar):** las imágenes se enlazan por sus
pares más fuertes, empezando por la imagen de referencia. Con **refinar**
activado (solo modelo homografía), todos los pares se resuelven juntos como
una sola cámara que gira. Así los errores pequeños se reparten en vez de
sumarse, y se cierran los bucles entre filas; esto quita casi todos los
fantasmas. También estima la distorsión de barril del objetivo (fuerte en los
gran angulares) y la corrige al renderizar. Los pares que no encajan en la
solución común se **descartan automáticamente**, porque suelen ser
coincidencias falsas o algo que se movió. La línea de estado indica cuántos se
descartaron y el **error típico por par** (1–3 px es bueno).

**Distorsión del objetivo.** **Distorsión del objetivo** fija qué ajusta el
refinado además de las rotaciones: **Desactivado (solo rotaciones)** para
objetivos sin distorsión (o fotos ya corregidas); **Barril / cojín (k1)**, por
defecto, para la simple curvatura de las líneas rectas; **Polinómica, de
bigote (k1, k2)** para la distorsión ondulada de muchos gran angulares, en la
que las líneas se curvan hacia un lado en el centro y hacia el otro en las
esquinas (k1·r² + k2·r⁴, como en Hugin y PTGui). Con **cada imagen su propia
distorsión** cada foto tiene sus propios valores, mantenidos cerca de los
comunes donde sus puntos dicen poco: para un zoom que se desplazó entre tomas
o fotos de dos objetivos. La rotación de cada foto se refina siempre por
separado. La línea de estado muestra los valores hallados. Si el error típico
por par baja claramente, el modelo más rico vale la pena; si no, quédese con el
más sencillo.

**Cielos nocturnos: emparejar por las estrellas.** Los puntos de esquina rara
vez emparejan tomas que solo muestran cielo: cada estrella se parece a todas
las demás. Por eso, cuando fallan los puntos de un par, se comparan sus
**estrellas**: triángulos de estrellas vecinas, por los ángulos entre ellas.
Esos ángulos no cambian al girar la cámara ni al girar el cielo, así que
emparejan incluso tomas hechas con minutos de diferencia. Esos pares llevan
*(estrellas)* en el menú **Par** y la línea de estado los cuenta. Solo se
aceptan pares con suficientes estrellas en el solapamiento y una buena parte de
ellas coincidiendo. Bastan unas docenas de estrellas, también entre las nubes.
Cuando las cámaras apuntan muy separadas (una fila hacia
arriba y otra hacia abajo), las esquinas lejanas de una foto quedan detrás de
la otra cámara; ahí solo se juzga la parte que cubren las coincidencias.

**Cielos nocturnos: plate solving.** Las fotos que son (casi) solo cielo (un
95 % o más, según lo mide el programa) se encuentran en un catálogo estelar
incluido en el programa (Hipparcos y Tycho-2, unas 42 000 estrellas hasta
magnitud 8): se identifican sus estrellas, sin ninguna pista de adónde apuntaba
la cámara. Dos de esas fotos que se solapan se enlazan entonces por las
estrellas identificadas en ambas, aunque el solapamiento sea pequeño o el
emparejamiento haya fallado, y un par mal emparejado se corrige. El catálogo
también mide exactamente la focal de cada foto, de modo que se tiene en cuenta
un zoom que se deslizó entre tomas con la misma focal EXIF. La lista de imágenes
marca las fotos encontradas con ★; la vista de la imagen da el centro
(ascensión recta, declinación), el número de estrellas identificadas y el
campo, y rodea esas estrellas en azul. Las fotos con paisaje quedan para el
otro emparejamiento. Tarda menos de un segundo por foto; **plate solving de las
fotos del cielo** lo desactiva.

**Cuadrícula celeste.** Con fotos halladas en el catálogo estelar,
**Mostrar ▾ → ⊕ Cuadrícula celeste** sobre la vista dibuja las coordenadas del cielo en la
panorámica, como la cuadrícula celeste de Siril: líneas de ascensión recta y
declinación con sus valores, y círculos con los nombres de las estrellas más
brillantes, de los objetos Messier y otros objetos de cielo profundo brillantes
(más al acercar; solo donde una foto muestra el cielo). Se basa en todas las
estrellas identificadas en las fotos, así que sigue la proyección, el cabeceo y
el alabeo de la panorámica; donde el cielo giró entre tomas es aproximada (la
esquina de la vista indica su precisión). Solo se dibuja en la vista, no se
guarda.

La **▾** de al lado elige lo que muestra la cuadrícula: la **Cuadrícula AR /
Dec**, una **Cuadrícula altura / acimut** (círculos cada 10° desde el horizonte
hacia arriba, las direcciones N, NE, E … y las líneas de acimut hasta 5° bajo
el horizonte; nivele primero el horizonte, las alturas se cuentan desde él),
las **Líneas de las constelaciones** entre sus estrellas principales, los
**Nombres de las constelaciones**, los **Límites de las constelaciones**
(constelaciones occidentales, de KStars) y los **Nombres de estrellas y
objetos**; con **Nombres de catálogo** se ven α Persei, M31 y NGC 869 en
lugar de Mirfak, la galaxia de Andrómeda y el cúmulo h Persei. La cuadrícula no se dibuja sobre el primer plano (árboles, colinas,
edificios); **También sobre el primer plano** la dibuja en todas partes. Los
colores de la cuadrícula, de la cuadrícula altura / acimut y de las
constelaciones se eligen en **Apariencia ▾ → Colores de las marcas**.

**Coordenadas celestes en FITS.** Un panorama guardado como FITS (con fotos
encontradas en el catálogo de estrellas) lleva también las coordenadas
celestes de cada píxel, en el estándar FITS (WCS), en su proyección. Siril,
PixInsight, astropy o DS9 muestran entonces la ascensión recta y la
declinación y pueden anotarlo. La precisión es la de la cuadrícula celeste
(una décima de grado aprox.); el mensaje al guardar dice *con coordenadas
celestes (WCS)*. Los archivos XISF también las llevan (como palabras clave
FITS). Igual un apilado guardado como FITS o XISF en Apilado de estrellas: la
imagen final se resuelve con su cielo (no las trazas estelares), y el registro
dice si se encontró.

**Un zoom que se movió.** Apuntando hacia arriba o hacia abajo, el anillo del
zoom puede girar por su propio peso entre tomas. Con archivos RAW se conoce la
distancia focal de cada foto: los puntos se buscan a la misma escala en todas,
y el refinado ajusta cada distancia focal por separado. La línea de estado
dice entonces *El zoom cambió entre las tomas (15–17 mm)*.

**El cielo que gira.** El cielo gira 15° por hora, así que filas tomadas con
diez minutos de diferencia lo ven desplazado 2,5°. Si las fotos
guardan su hora (los archivos RAW, y también JPEG, TIFF o PNG que conservan los
datos de la cámara), el refinado mide ese giro a partir de los pares por
estrellas junto con los pares del suelo, y las cámaras quedan bien colocadas.
La línea de estado dice *el cielo giró 14,9°/hora entre las tomas*: cerca de 15
significa que funcionó. Al componer, las estrellas de todas las fotos se
muestran como estaban en un mismo momento (la mitad de la sesión), mientras el
suelo y el resplandor del cielo se quedan donde estaban; junto a árboles y
otras siluetas cada foto queda tal como se tomó.

**Botones:**

- **Emparejar**: empareja los pares elegidos en el menú Pares (en paralelo),
  luego coloca y refina.
- **Reemparejar par**: empareja solo el par mostrado, con los ajustes actuales.
- **Descartar par**: deja de usar el par mostrado (para una coincidencia que se
  ve que está mal); la colocación se rehace sin él.
- **Ejecutar todos los pasos**: puntos clave, emparejado, colocación y vista
  previa de una vez.

La vista **Coincidencias del par** muestra dos imágenes lado a lado:

- **líneas verdes**: inliers (coincidencias correctas)
- **líneas rojas**: valores atípicos. Ocúltelos con el interruptor
  **valores atípicos**.

El menú **Par** lista los pares aceptados con su número de inliers. Los pares
marcados como *descartados* fallaron alguna comprobación; el texto bajo el
menú dice por qué.

**Cómo se ve un buen resultado:** decenas de líneas verdes o más, todas con el
mismo desplazamiento, y un error medio de 1–2 px.

**Imágenes no enlazadas:** una imagen sin ningún par aceptado con el resto se
marca `SIN ENLAZAR` en la lista y **queda fuera de la panorámica**, para que no la
estropee. Active **mostrar imágenes no enlazadas** (encima de la imagen; solo aparece si hay imágenes así) para ver
esas imágenes en una fila bajo la panorámica y colocarlas a mano con
**Ctrl+arrastrar**.

**Puntos de control a mano.** Cuando dos imágenes no se emparejan solas (un
cielo de poco contraste, la hierba bajo el trípode, un par mal emparejado),
coloque usted los puntos que se corresponden, como en PTGui: **✚ Puntos de
control…** en el panel de emparejado abre las dos imágenes del par mostrado una
al lado de la otra, cada una con su propio zoom. Elija otras imágenes con
**Izquierda** / **Derecha**, o recorra los pares uno a uno con **◀ Par** y
**Par ▶**. Haga clic en un punto de una imagen y luego en el
mismo punto de la otra; **ajustar a estrellas** lleva el clic al centro de la
estrella más cercana. Para el modelo habitual (homografía) bastan dos puntos;
ponga 4–8 repartidos por el solapamiento. Con suficientes puntos, una línea en
cada uno muestra dónde lo pone el ajuste (línea larga: punto erróneo; clic
derecho lo quita), y una cruz amarilla indica dónde debería estar la pareja de
un punto nuevo. Marque **los puntos son estrellas** para puntos en el cielo
entre tomas separadas por minutos. **✔ Usar los puntos** crea el par: sustituye
cualquier otro resultado de estas dos imágenes, se conserva al emparejar de nuevo
(**Reemparejar par** lo sustituye), el refinado nunca lo descarta y se guarda en el
proyecto.

También puede hacer clic primero en varios puntos de una imagen y después en los
mismos puntos de la otra, en el mismo orden: los que esperan pareja son amarillos
y llevan número. Los puntos aún no usados se conservan al cerrar el editor o
mostrar otro par (hasta cerrar el programa): abra de nuevo las mismas dos
imágenes y ahí estarán.

**Sus puntos deciden.** Donde los puntos que usted colocó no coinciden con los
pares hallados automáticamente, las fotos siguen sus puntos; los pares
automáticos que entonces quedan muy desviados los descarta el refinado (con
**refinar** activado). La línea de estado dice lo bien que encajan sus puntos. Si
una foto está en el sitio equivocado y sigue ahí, o se mueve su vecina en su
lugar, ponga puntos entre esa foto y **dos** de sus vecinas: un solo par no puede
decir cuál de sus dos fotos es la errónea. Si sus puntos no encajan aunque cada
uno marque lo mismo en ambas fotos, use **Descartar par** en un par erróneo de
estas fotos.

### 4.4 Paso 3: proyección

Vea [Proyecciones](#6-proyecciones) para saber cómo es cada una.

| Control | Significado |
|---|---|
| **Menú de proyección** | 14 proyecciones, ver [Proyecciones](#6-proyecciones) |
| **Focal (× auto)** | La focal se estima a partir de las coincidencias. Este deslizador la escala. Si la panorámica parece comprimida o estirada a lo ancho, pruebe valores entre 0,8 y 1,2. |
| **Guiñada (°)** | Gira toda la panorámica a izquierda o derecha: elige qué dirección queda en el centro. Útil en panorámicas de 360° (p. ej. para poner el núcleo de la Vía Láctea en el centro y no en el borde). El programa la ajusta solo cuando una panorámica que no da la vuelta completa quedaría con un extremo cortado y mostrado en el otro borde; un valor puesto por usted se conserva. |
| **Cabeceo (°)** | Inclina toda la panorámica arriba o abajo. Úselo para **enderezar un horizonte curvado** (por ejemplo si la cámara apuntaba hacia abajo). |
| **Alabeo (°)** | Gira toda la panorámica sobre sí misma. Úselo para nivelar un horizonte inclinado. |
| *Control fino* | Guiñada, cabeceo y alabeo tienen cada uno un deslizador, un campo numérico y **◀ ▶**. Los deslizadores de cabeceo y alabeo son finos cerca de 0° (donde suelen estar las correcciones) y gruesos más lejos. Arrastre el campo numérico despacio para 0,02° por píxel, o haga clic y escriba; un doble clic pone 0°. **◀ ▶** avanzan 0,1° (con Mayús, 1°). |
| **⟷ Horizonte automático** | Encuentra el horizonte en la vista previa y ajusta cabeceo y alabeo para que quede recto (la guiñada se mantiene). Ver abajo. |
| **✎ Horizonte a mano** | Haga clic usted en puntos a lo largo del horizonte y luego **✔ Nivelar horizonte**. Ver abajo. |
| **⊙ Centrar un punto** | Haga clic en un punto de la panorámica: yaw y pitch lo giran al centro de la vista; roll se mantiene. Ver abajo. |
| **Restablecer focal / guiñada / cabeceo / alabeo** | Devuelve estos cuatro deslizadores a sus valores por defecto. |

El título de la vista muestra el tamaño de la panorámica, la focal en píxeles,
el campo de visión de la imagen de referencia y el error típico de alineación.

Estos controles actualizan la vista previa al instante (una vez que existe).

**Enderezar el horizonte automáticamente.** Una panorámica rara vez sale con
el horizonte recto: si la foto de referencia apuntaba un poco arriba o abajo,
el horizonte se curva en ola o en U, y un trípode sin nivelar lo inclina.
**⟷ Horizonte automático** encuentra el borde del cielo en la vista previa
(donde el cielo se junta con el suelo, columna a columna), lo suaviza con una
curva de 4.º orden (árboles sueltos, colinas y farolas cuentan menos) y gira la
vista (**cabeceo** y **alabeo**; la **guiñada** se mantiene) hasta que todos
sus puntos están a la misma altura. En la esfera es exacto: un horizonte
nivelado es una recta a través de una panorámica cilíndrica, esférica,
Mercator, Hammer o Mollweide; en rectilínea queda en la línea central, el único
sitio donde allí es recto. El horizonte hallado se dibuja en verde (con las
**superposiciones** activadas), así se ve quedar recto; la línea de estado dice
cuánto se desviaba. Deshacer (Ctrl+Z) recupera los ángulos anteriores. El borde
del cielo es la silueta, no siempre el horizonte real: en una panorámica de
menos de 90° una pendiente del terreno parecería una inclinación, por eso allí
no se aplica un alabeo de más de 8°. En una panorámica de más de 200° el
horizonte es un círculo alrededor de la cámara: ahí se toma el círculo en el que
están los pasos de claro a oscuro de la mayoría de las columnas, así que la hierba
clara o un camino bajo la silueta no lo engañan.

**Marcar el horizonte a mano.** Donde la silueta no es el horizonte (colinas,
una ciudad, niebla), **✎ Horizonte a mano** permite marcarlo: haga clic en 2 o
más puntos a lo largo del horizonte en la panorámica, repartidos por su
longitud (clic derecho quita el más cercano). Se traza una curva por ellos (de
4.º orden; por 4 puntos, de 3.º); **✔ Nivelar horizonte** (o Intro) lo nivela
como arriba, Esc cancela.

**Bastan dos puntos** para un horizonte recto pero inclinado: la recta que pasa por ellos fija el roll; 4 o más siguen un horizonte que se curva. **⊙ Centrar un punto**: haga clic en un punto de la panorámica (en el horizonte, una cumbre, un edificio) y yaw y pitch giran la vista para que quede en el centro, a la altura del horizonte en una vista cilíndrica o esférica. **▦ Cuadrícula** sobre la vista pone encima una cuadrícula de líneas rectas (solo la vista), para juzgar si el horizonte y las verticales han quedado rectos.

Ambos se ofrecen solo donde un horizonte nivelado puede ser recto:
rectilínea, cilíndrica, esférica, Mercator, Hammer y Mollweide, no para
pequeño planeta, túnel, ojo de pez, estereográfica ni las proyecciones
transversas.

### 4.5 Paso 4: composición

| Control | Significado |
|---|---|
| **Fusión** | *Avanzado.* **inteligente** (por defecto): fusión multibanda con eliminación de fantasmas. El detalle fino viene de una sola imagen en cada sitio, así que no hay imágenes dobles de personas, luces u objetos cercanos. Las diferencias de brillo se funden en una zona amplia, así que no hay uniones duras. Donde las imágenes solapadas no concuerdan (algo se movió), toda esa zona se toma de una sola imagen. **difuminado**: mezcla suave simple; muestra fantasmas donde algo se movió. **costura**: cada píxel de la imagen más central; sin fantasmas, pero con uniones duras. **media**: media simple; sobre todo para comprobar la alineación. |
| **Tamaño de vista previa (px)** | *Avanzado.* Tamaño de la vista previa (lado mayor). Más grande es más nítido pero más lento. Al hacer zoom se renderiza el detalle de todos modos (ver [Moverse por la vista](#5-moverse-por-la-vista)). |
| **Exposición (EV)** | Aclara u oscurece toda la panorámica, de −3 a +8 EV (+1 EV = el doble de brillo). Las panorámicas astronómicas oscuras suelen necesitar de +1,5 a +4. |
| **Brillo (sel.)** | *Avanzado → Corregir una foto.* Factor de brillo de las imágenes **seleccionadas**. |
| **mostrar imágenes no enlazadas** | Encima de la imagen, solo si hay imágenes sin enlazar. Las muestra en una fila bajo la panorámica, para colocarlas a mano; mientras se muestran, también están en el archivo guardado. |
| **Exposición automática** | Fija la **Exposición** a partir de la vista previa actual: el brillo típico a gris medio, sin recortar más del 0,5 % más brillante (estrellas, farolas). |
| **Igualar** | Hace las fotos igual de luminosas y del mismo color donde se solapan: factores de brillo y de color por foto, medidos en todo el solapamiento, también en el cielo liso (las zonas quemadas y las nubes que pasan no cuentan). Los móviles cambian la exposición y el balance de blancos de una toma a otra, lo que se ve como un cielo a manchas. **tras emparejar** (marcado al principio) lo hace por sí solo tras cada emparejamiento, salvo en fotos del cielo nocturno, donde **◌ Viñeteo** lo hace mejor. **↺ Como se tomaron** quita los factores. |
| **◌ Viñeteo** | Mide las esquinas más oscuras de las fotos (viñeteo) en los solapes, junto con el brillo de cada foto, y quita ambos: sin bandas en un cielo azul o nocturno despejado donde se unen las fotos. Una sola caída para todas las fotos (un objetivo). Otro clic lo desactiva; se guarda en el proyecto. **Viñeteo: esquinas más oscuras (EV)** (Avanzado) debajo fija la cantidad a mano, también sin medir (entonces una caída simple); **Viñeteo ±** en *Corregir la imagen elegida* cambia la parte de una foto (−1 ninguna, +1 el doble). **Degradados por foto** (activado) mide también el degradado propio de cada foto, un lado más claro que el otro, y lo quita: para costuras donde el cielo se aclaró por un lado mientras se tomaba el panorama (una ciudad, el amanecer, la luna), un destello o un objetivo más oscuro por un lado. Solo se quita lo que hace que las fotos no coincidan; el degradado propio del cielo se queda (para la extracción de fondo después). La línea de estado indica el mayor degradado encontrado. |
| **Restablecer desplazamientos** | Deshace todos los desplazamientos manuales. |
| **Recorte automático** | Recorta la panorámica al mayor rectángulo cubierto por completo por imágenes, así desaparecen los bordes negros e irregulares. La vista previa muestra entonces el resultado recortado, y **⬇ Guardar panorámica…** lo guarda. La línea de estado dice cuánto se conserva. Enderece antes el horizonte (cabeceo, alabeo); una panorámica curvada deja solo un rectángulo estrecho. |
| **Quitar recorte** | Quita el recorte. El recorte también se quita solo cuando cambia algo que mueve las imágenes (proyección, focal, guiñada, cabeceo, alabeo, desplazamientos, emparejado). |
| **✂ Recortar** (sobre la vista) | Marque la parte de la panorámica que se queda: arrastre un marco, ajústelo por sus bordes o esquinas, arrastre dentro para moverlo y pulse **✂ Recorte: hecho** (Esc cancela). Solo esa parte se calcula y se guarda: una panorámica grande necesita menos memoria y no hace falta la pestaña Posprocesado solo para recortar. Se quita como el recorte automático y desaparece al cambiar la geometría. |
| **⬇ Guardar y posprocesar…** (recuadro de abajo a la derecha) | Guarda la panorámica y la abre después en la pestaña Posprocesado. |
| **◧ Rellenar zonas vacías** (paso 4) | Rellena las esquinas y bordes vacíos con cielo y suelo inventados (autocompletar), ver abajo. |
| **Mover la seleccionada ← ↑ ↓ →** | *Avanzado → Corregir una foto.* Mueve la imagen actual un píxel de vista previa (ver abajo). |
| **Corregir la imagen elegida** | *Avanzado → Corregir una foto.* Gira a mano la imagen elegida en torno a su propio centro y suma a su distorsión del objetivo (k1, k2), ver abajo. |

En la vista **Panorámica** se dibuja y numera el contorno de cada imagen:

- **línea naranja gruesa**: la imagen actual
- **azul claro discontinua**: otras imágenes seleccionadas
- **zigzag cian**: la imagen de referencia
- **blanca fina**: las demás imágenes
- **líneas amarillas** de centro a centro: los enlaces usados para colocar las imágenes

Desactívelos con **superposiciones** en la barra de herramientas para ver la
panorámica sola.

**Haga clic dentro de un contorno** para seleccionar esa imagen (también con
las superposiciones desactivadas).

**Mover imágenes a mano:** mantenga **Ctrl** y arrastre una imagen, o use las
flechas del teclado o los botones de desplazamiento. La imagen se mueve junto
con las imágenes unidas a ella más lejos de la referencia (por los enlaces
amarillos). La imagen de referencia no se mueve; use cabeceo y alabeo para
mover todo.

**Corregir una imagen.** **Corregir la imagen elegida** (bajo los botones
de mover) gira la imagen elegida en torno a su propio centro (**Giro (°)**),
para una foto algo girada respecto a sus vecinas, y suma a su distorsión del
objetivo: **Distorsión k1 +** curva las líneas rectas (− barril, + cojín),
**Distorsión k2 +** actúa sobre todo en las esquinas; con el signo opuesto a k1
corrige la distorsión de bigote. Debajo se muestran los valores que halló el
refinado. Las correcciones se aplican a todas las imágenes elegidas;
**Distorsión a todas las imágenes** da a cada imagen los mismos k1 y k2 (un
objetivo), **Restablecer** las quita. Se pueden deshacer, se guardan en el
proyecto y un nuevo refinado las conserva.

**Máscaras de imagen fuente.** Donde la fusión elige la foto equivocada (un
árbol o una persona que se movió, un coche, un fantasma), dígale cuál usar:
**✐ Máscaras de imagen** sobre la vista. Mayús+clic en la panorámica elige la
imagen bajo el cursor (otro Mayús+clic: la siguiente imagen ahí; su contorno se
dibuja en su color), o escriba su número. Luego pinte con el botón izquierdo
dónde debe usarse esa imagen; el derecho borra. Cada imagen tiene su propia
máscara, así que pinte tantas imágenes como necesite (la fila bajo los botones
las enumera; ✕ quita una). Las máscaras se muestran tintadas y numeradas, la
vista previa se actualiza tras cada trazo y el borde es suave, de modo que el
cambio no deja costura. Las máscaras pertenecen a la imagen (se quedan en su
sitio al cambiar la proyección o el recorte), se pueden deshacer y se guardan en
el proyecto.

**Rellenar zonas vacías (autocompletar).** **◧ Rellenar zonas vacías** en el
paso 4 rellena las partes del rectángulo que ninguna foto cubre (esquinas y
bordes vacíos; dentro del marco de recorte si lo hay) con contenido inventado
que continúa lo que hay alrededor, como hace Microsoft ICE: el cielo sigue con
su brillo y color, con estrellas y grano copiados de las fotos, el suelo con su
hierba. Cada pequeña parte de la zona vacía toma el trozo más parecido de las
fotos, de lo grueso a lo fino, y a tamaño completo se copia el detalle
fotografiado. La vista previa lo muestra y al guardar se hace a tamaño completo
(el mensaje dice qué parte se inventó). Sirve para un cielo un poco corto
arriba o un borde irregular; una zona vacía grande se convierte en un cielo
plausible pero inventado. Es inventado: revíselo antes de publicar y dígalo
donde importe (concursos, ciencia). Mientras está activado, una línea naranja encima de la vista lo indica, y un archivo FITS o XISF no recibe coordenadas celestes (las estrellas inventadas no son reales).

### 4.6 Paso 5: estirado

Este paso se muestra en modo Noche (también con **Simple** activado).

Las imágenes astronómicas (y los revelados RAW oscuros) suelen ser
**lineales**: el detalle interesante está en el pequeño porcentaje más oscuro
del rango de brillo y la imagen parece casi negra. El estirado del histograma
lo hace visible.

| Control | Significado |
|---|---|
| **Histograma** | Distribución del brillo de la vista previa de la panorámica (en la vista Panorámica) o de la imagen actual (en las otras vistas), en escala logarítmica. La **línea azul** marca el punto negro, la **línea blanca** el punto blanco, y la **curva naranja** muestra cómo el brillo de entrada (de izquierda a derecha) pasa al brillo de salida (de abajo arriba). |
| **Punto negro** | Todo lo que tenga este brillo o menos se vuelve negro. Póngalo justo bajo el fondo del cielo (el borde izquierdo del pico principal del histograma). |
| **Medios tonos** | Aclara (valores más pequeños) u oscurece (valores más grandes) los tonos medios sin recortar. 0,5 es neutro. Las imágenes de cielo profundo suelen necesitar 0,005–0,05. |
| **Punto blanco** | Todo lo que tenga este brillo o más se vuelve blanco. |
| **Estirado automático** | Fija los tres a partir del histograma actual: punto negro justo bajo el fondo del cielo, medios tonos para que el fondo quede en torno al 25 % de gris (la misma idea que el estirado automático de pantalla de PixInsight). |
| **Restablecer estirado** | Vuelve a sin estirado (0 / 0,5 / 1). |

- El estirado solo cambia cómo se **muestran** las imágenes y cómo se guarda la
  panorámica como TIFF, PNG o JPEG. El emparejado trabaja siempre con los datos
  originales.
- **Los archivos FITS** reciben un estirado automático para verlos al cargarlos,
  basado en todas las imágenes FITS cargadas juntas.
- Cambiar el estirado es instantáneo: no hay que recalcular nada.
- La **Exposición** se aplica antes del estirado.

**Vista: lo que ve y lo que se guarda.** **Vista** sobre la vista previa
elige cómo se muestra la panorámica en la pantalla. **Como se guarda** (por defecto)
muestra lo que escribirá **Guardar panorámica…**: la imagen estirada o, cuando el archivo
reciba datos lineales, esos datos aclarados solo para la pantalla. Las demás
entradas son los modos de visualización de Siril: *Lineal*, *Logaritmo*, *Raíz
cuadrada*, *Al cuadrado*, *Asinh*, *AutoStretch* o *Ecualización del
histograma*, con **Low** y **High**: los valores bajo Low son negros, sobre High
blancos (para datos lineales débiles pruebe High en torno a 0,01–0,1; ↺ los
restablece). Solo cambian la pantalla, nunca el archivo, y a su lado queda la
nota naranja **solo vista**; los cambios del estirado no se ven en ellos, así que
juzgue el estirado en **Como se guarda**. En modo Noche, una línea bajo la barra de
herramientas dice qué tendrá el archivo. Si tendrá datos lineales, **5 · Estirado** está
en gris, porque el estirado no estaría en el archivo: elija **Estirada (para ver)** sobre
**Guardar panorámica…** para guardarlo estirado. Vea *Lo que ve y lo que se guarda* en el
capítulo 13. El resultado del apilado de estrellas y la pestaña
Posprocesado tienen el mismo menú.

### 4.7 Deshacer, rehacer y proyectos

**Deshacer / rehacer:** **↶** y **↷** sobre la vista, o **Ctrl+Z** y **Ctrl+Y** (también **Ctrl+Mayús+Z**). La línea de
estado dice qué se deshizo, p. ej. *«Deshecho: Cabeceo (°) 0 → 10»*.

- Se puede deshacer: cada deslizador, menú e interruptor de los ajustes;
  añadir, quitar y reordenar imágenes; los resultados del emparejado
  (Emparejar, Reemparejar, Descartar); la imagen de referencia; los
  desplazamientos manuales; el brillo; el recorte automático.
- Arrastrar un deslizador cuenta como **un** paso, por mucho que arrastre. Los
  cambios en dos controles distintos son siempre dos pasos.
- Las imágenes quitadas se guardan en memoria para deshacer, así vuelven al
  instante, junto con sus resultados de emparejado.
- Se guardan los últimos 100 pasos. No se puede deshacer: lo que solo afecta a
  la vista (zoom, qué vista se muestra, superposiciones), **RAW con** y
  **RAW a medio tamaño**, y guardar archivos.

**Proyectos:** **⬇ Guardar proyecto…** (arriba en la columna izquierda) escribe
un archivo de proyecto con la extensión **`.ppr`**. **⇪ Abrir proyecto…**
lo vuelve a cargar. También puede escribir la ruta de un archivo `.ppr` en
el campo de ruta y pulsar Intro, o iniciar el programa con él:
`panostitch mi_pano.ppr`. Los proyectos guardados con versiones
anteriores (`.panoproj`) se siguen abriendo y conservan su nombre al guardarlos.

Un proyecto guarda:

- las imágenes (ruta completa y ruta relativa al archivo de proyecto)
- todos los ajustes: deslizadores, menús, interruptores, incluido el estirado
- los resultados del emparejado, así no hay que volver a emparejar
- los desplazamientos manuales, los factores de brillo, la imagen de
  referencia y el recorte
- **RAW con** y **RAW a medio tamaño**, para que las imágenes se carguen igual

**No** contiene las imágenes en sí; se cargan de sus archivos. Si mueve las
fotos junto con el archivo de proyecto (p. ej. toda la carpeta), se siguen
encontrando por la ruta relativa. Los archivos que falten se indican y se
omiten.

Los ajustes están en el archivo como texto legible (formato TOML); los puntos de
coincidencia van comprimidos y ocupan unos 15 kB por imagen. Los proyectos
guardados antes de la versión 0.6 se abren igual que antes y se reducen al
guardarlos de nuevo. La versión 0.5 abre un proyecto de la 0.6, pero vuelve a
emparejar las imágenes.

---

## 5. Moverse por la vista

| Acción | Ratón | Teclado | Botón |
|---|---|---|---|
| Desplazar | arrastrar con el botón **izquierdo** | flechas (vistas Imagen y Par) | |
| Acercar | rueda hacia arriba | `+` | **Mostrar ▾ +** |
| Alejar | rueda hacia abajo | `-` | **Mostrar ▾ −** |
| Restablecer zoom | | `F`, `0` o `Inicio` | **Ajustar** |
| Seleccionar imagen (vista Panorámica) | clic dentro de su contorno | | |
| Mostrar / ocultar contornos, números, enlaces | | | interruptor **superposiciones** |
| Mover imagen (vista Panorámica) | **Ctrl + arrastrar** | flechas (`Mayús` = 10 pasos) | **← ↑ ↓ →** |
| Deshacer | | `Ctrl+Z` | **↶** |
| Rehacer | | `Ctrl+Y` o `Ctrl+Mayús+Z` | **↷ Rehacer** |

Los botones **Imagen + puntos clave**, **Coincidencias del par** y
**Panorámica** cambian entre las tres vistas.

**Otros atajos** (pase el ratón sobre un botón para ver su atajo):

| Teclas | Unión de panorámicas | Apilado de estrellas |
|---|---|---|
| `Ctrl+Intro` | **▶ Ejecutar todos los pasos** | **▶ Iniciar** |
| `P` / `Ctrl+P` | `P`: **◐ Vista previa** | `Ctrl+P`: **◐ Vista previa rápida** |
| `Ctrl+S` | guardar el proyecto (directamente en el archivo abierto; la primera vez pide un nombre) | igual |
| `Ctrl+Mayús+S` | **⬇ Guardar panorámica…** | |
| `Ctrl+O` | **⇪ Abrir proyecto…** | igual |
| `Esc` | | cancelar el apilado en curso |
| `F` | ajustar la imagen a la vista | igual |
| `F1` | este manual, en el capítulo de la pestaña | igual |

En macOS use `Cmd` en lugar de `Ctrl`.

**Cerrar la ventana** pregunta antes si hay un apilado en marcha o si el
trabajo de una pestaña no está guardado en un archivo de proyecto. Puede
entonces guardar el proyecto, salir de todos modos o cancelar.

**Zoom nítido:** la vista previa es una imagen reducida. Cuando acerca la
panorámica y se detiene un momento, la zona visible se vuelve a renderizar a
resolución de pantalla desde las imágenes originales, para revisar detalle fino
y uniones.

---

## 6. Proyecciones

Una panorámica abarca más de lo que puede mostrar una foto plana, así que el
programa debe *proyectar* la vista sobre una imagen plana. Cada proyección
deforma algo:

| Proyección | Aspecto | Ideal para | Límites |
|---|---|---|---|
| **rectilínea** | una foto normal: las rectas siguen rectas | panorámicas estrechas (hasta ~100°), arquitectura, mosaicos de telescopio | los bordes se estiran muchísimo al ensanchar la vista |
| **cilíndrica** | las rectas horizontales se curvan, las verticales siguen verticales | la mayoría de panorámicas horizontales | no para vistas altas (arriba y abajo se estiran) |
| **esférica** (equirrectangular) | como la cilíndrica, con menos estiramiento vertical | panorámicas muy anchas o de 360°, visores de panorámicas | las rectas se curvan |
| **Mercator** | entre cilíndrica y esférica | panorámicas anchas con algo de altura | estira cerca de arriba y abajo |
| **estereográfica** | como un ojo de pez, mantiene las formas redondas | campos de visión muy amplios, tomas creativas | curvatura fuerte |
| **cilíndrica transversal** | la cilíndrica puesta de lado: las verticales se curvan, las horizontales siguen rectas | **panorámicas verticales** (del horizonte al cenit), el arco de la Vía Láctea en vertical | no para barridos horizontales amplios (se envuelven por arriba y abajo) |
| **Mercator transversal** | como la cilíndrica transversal, menos estirada a los lados | panorámicas verticales con algo de anchura | como arriba |
| **ojo de pez** (equidistante) | imagen redonda, distancia al centro proporcional al ángulo | **vistas de todo el cielo**: incline con Cabeceo para que el cenit quede en el centro | bordes comprimidos |
| **ojo de pez equisólido** | imagen redonda que mantiene las áreas en proporción | vistas de todo el cielo, como se ven la mayoría de ojos de pez | bordes aún más comprimidos |
| **pequeño planeta** | el suelo en el centro, el cielo alrededor como un anillo | panorámicas de 360° con suelo, creativo | necesita una panorámica que llegue muy abajo |
| **túnel** | el cielo en el centro, el horizonte alrededor | cielos nocturnos de 360°, trazas estelares, árboles desde abajo | necesita una panorámica que llegue muy arriba |
| **ortográfica** | un globo visto desde fuera | creativo; muestra media esfera | los bordes muy comprimidos |
| **Hammer** (Hammer–Aitoff) | un mapa ovalado de toda la esfera con áreas relativas correctas | panorámicas de esfera completa en una imagen, mapas estelares de todo el cielo | formas deformadas cerca de los bordes |
| **Mollweide** | un mapa ovalado de igual área, más plano en los polos | como Hammer; el mapa clásico de todo el cielo en astronomía | formas deformadas cerca de los bordes |

Si el horizonte parece una sonrisa o un ceño, ajuste **Cabeceo (°)**. Si está
inclinado, ajuste **Alabeo (°)**. **Guiñada (°)** gira la vista hacia los lados.
En las vistas de ojo de pez, pequeño planeta y túnel, el cabeceo decide qué
queda en el centro.

---

## 7. Consejos para buenas panorámicas

- **Solape** las tomas vecinas un 30–50 %, también entre filas. Para mosaicos
  de telescopio suele bastar un 15–25 %.
- **Gire la cámara** alrededor del objetivo, no alrededor de usted. Use un
  trípode si puede, idealmente con una rótula panorámica.
- **Bloquee la exposición, el balance de blancos y el enfoque** (modo manual),
  para que todas las tomas coincidan.
- **Sujete el anillo del zoom con cinta** en panorámicas nocturnas: apuntando
  hacia arriba, un zoom puede desplazarse. PanoStitch lo resuelve, pero una
  focal fija empareja mejor.
- Evite objetos en movimiento en las zonas de solape, o captúrelos en una sola
  toma.
- **Mantenga la cámara nivelada.** Una cámara inclinada curva el horizonte
  (se corrige con cabeceo y alabeo).
- En series largas, revise primero el resultado con **RAW a medio tamaño**
  activado.
- No guarde el resultado en la carpeta de las imágenes de origen si carga las
  imágenes por carpeta. Los archivos llamados `panorama…` se omiten, pero otros
  nombres no.

---

## 8. Apilado de estrellas

La pestaña **Apilado de estrellas (paisaje / trazas)** (en modo Noche) combina muchas
exposiciones de la misma escena en una sola imagen: un cielo con poco ruido y
estrellas nítidas, o trazas estelares. Está hecha para la astrofotografía de
paisaje: la cámara está en un trípode, el cielo se mueve entre tomas, el primer
plano no.

Funciona como Sequator, con lo que a Sequator le falta: tomas bias y flat dark,
salida lineal de 32 bits, una imagen de primer plano aparte, trazas estelares
sin huecos, detección automática del cielo y nada de caja negra: cada toma se
mide y puntúa, un gráfico muestra las medidas y un registro lista cada paso con
lo que hizo y cuánto tardó.

```
┌──────────────────────┬───────────────────────────────────┬─────────────────────────┐
│ Fotos                │ [Toma base] [Resultado]           │ Después del apilado     │
│  Lights              │ [Informe de tomas]                │  Fondo, Color           │
│  Toma base           │                                   │  Ruido de color         │
│  ▸ Darks, flats …    │   toma base (dibuje aquí el       │  Contaminación lum.     │
│  Añadir Quitar       │   cielo), resultado tal como se   │  Brillo, Tono …         │
│  opciones del grupo  │   guardará, o informe de tomas    │                         │
│                      │                                   │ ── siempre visible ──   │
│ Qué crear            │                                   │ Guardar como …          │
│  Preajuste           │                                   │ [Carpeta…]              │
│  Composición         │                                   │ qué tendrá el archivo   │
│  Región del cielo    │                                   │ [Vista prev.] [Iniciar] │
│  ▸ Avanzado          │ línea de estado                   │ [Guardar resultado…]    │
└──────────────────────┴───────────────────────────────────┴─────────────────────────┘
```

**Haga clic en una entrada** de la lista de entradas o de la lista de ajustes:
sus opciones y una explicación aparecen bajo las listas.

**Los preajustes** (sobre la lista de ajustes) lo fijan todo para un tema
típico con un clic: **Paisaje con Vía Láctea** (congelar suelo, cielo
detectado automáticamente, corrección de distorsión, contaminación lumínica),
**Trazas estelares** (huecos rellenados) y **Cielo profundo (telescopio)** (todo
cielo, extracción de fondo, calibración de color, estirado automático). Cada
ajuste se puede seguir cambiando. Durante una ejecución, una barra de progreso
bajo la vista muestra el paso, el tiempo transcurrido y el tiempo restante
estimado. Al terminar, aparece un pequeño **informe** arriba del panel
derecho: cuántas tomas se apilaron de cuántas (contando las descartadas y
excluidas), las tomas de calibración, cuánto tardó, el tamaño del resultado y
el archivo guardado con su tamaño, o qué salió mal. × lo cierra.

### 8.1 Inicio rápido

1. Resalte **Lights**, haga clic en **Añadir…** y elija las tomas de estrellas
   (o escriba la ruta de un archivo o carpeta en el campo de ruta y pulse
   Intro).
2. Resalte **Región del cielo**, elija **Línea límite** y arrastre una línea a
   lo largo del horizonte en la vista de la toma base, o haga clic en
   **◎ Detectar cielo** y corrija la máscara con el pincel. Las estrellas solo
   se buscan en el cielo.
3. Haga clic en **◐ Vista previa rápida**: un resultado pequeño y rápido de
   hasta 10 tomas, para comprobar los ajustes. No se guarda nada.
4. Mire el recuadro de abajo a la derecha, siempre visible: en **Guardar como**
   escriba un nombre de archivo (o una ruta completa) o elija uno de los nombres
   sugeridos en la lista de al lado, elija el tipo de archivo en la segunda
   lista y la carpeta con **Carpeta…** (por defecto: `stacked.tif` junto a la
   primera toma de estrellas). Si el archivo ya existe, el nuevo se llama
   `stacked_2.tif` y el recuadro lo dice (**reemplazarlo** escribe sobre el
   anterior). Un nombre que usted escriba o elija se mantiene, con un aviso si
   ya existe; **siguiente nombre libre** añade un número. Es igual en todas las
   pestañas. Una frase dice qué tendrá el
   archivo. Si no hay espacio suficiente para las tomas aparece una línea
   naranja (⚠); cuánto necesitan se ve al dejar el ratón sobre **▶ Iniciar**.
   Luego haga clic en **▶ Iniciar**.
5. Ajuste el posprocesado a la derecha; el resultado se actualiza al momento.
   Haga clic en **⬇ Guardar resultado…** para guardarlo de nuevo con los
   ajustes nuevos. Cuando el resultado ya no es el del archivo, junto al
   botón aparece *cambiado desde que se guardó*.

### 8.2 Archivos de entrada

| Entrada | Qué fotografiar |
|---|---|
| **Lights** (*Imágenes de estrellas* en modo simple) | Las tomas del cielo: misma focal, apertura y exposición. Lo mejor es RAW; TIFF, FITS o XISF solo si los datos siguen siendo lineales (sin editar). **Normalización** y **Quitar el gradiente de cada toma**: ver debajo de la tabla. |
| **Toma base** (*Imagen base* en modo simple) | La toma a la que se alinean las demás. Vacía = el light del medio. Elija otra en la lista junto a **Toma base**, o elija un light en su lista y haga clic en **Usar como base**. |
| **Darks** (*Imágenes de ruido* en modo simple) | Tomas oscuras: tapa puesta, mismo ISO y tiempo de exposición, hechas justo antes o después de las tomas de estrellas. Quitan el ruido térmico y los píxeles calientes. |
| **Tomas bias** (*Imágenes bias* en modo simple) | Exposición más corta, tapa puesta, mismo ISO. |
| **Flats** (*Imágenes de viñeteo* en modo simple) | Tomas planas: una superficie blanca iluminada de forma uniforme, misma focal y apertura. Corrigen esquinas más oscuras y sombras de polvo. |
| **Flat darks** (*Imágenes flat dark* en modo simple) | Darks para los flats: mismo ISO y tiempo de exposición que los flats. |
| **Imagen de primer plano** | Opcional: una toma del suelo desde la misma posición del trípode – en la hora azul, con exposición larga o ISO bajo. Sustituye el primer plano apilado (ruidoso, oscuro) bajo la región del cielo. **Igualar brillo al suelo apilado** la ajusta al suelo apilado; **Exposición (EV)** la aclara u oscurece a partir de ahí. Necesita una región del cielo. |
| **Salida** | Se fija en la fila **Guardar como**: nombre, tipo y carpeta. `.tif` / `.png` (16 bits), `.jpg` (8 bits), o `.fits` / `.xisf` (coma flotante de 32 bits, lineal, para procesar después en Siril, PixInsight, etc.). |

**Fotos en vertical** (cámara girada): se apilan derechas. Tras aplicar los
darks y flats (que necesitan la orientación del sensor), cada fotograma se gira
según lo que la cámara anotó en el fotograma base. La vista previa, la región de
cielo que dibuja y el apilado guardado quedan derechos. Un proyecto o ajuste
guardado antes de la versión 0.4.1 con una región de cielo dibujada a mano
conserva la orientación antigua (tumbada), para que la línea dibujada siga
encajando.

Todas las tomas de calibración son opcionales. Incluso unos pocos darks ayudan
mucho a ISO alto.

**La normalización** lleva el cielo de cada toma al de la toma base antes de
combinarlas: *Aditiva* desplaza el nivel de cada toma (para un fondo que
cambia: contaminación lumínica, la Luna, el crepúsculo), *Multiplicativa* lo
escala (para otras exposiciones o noches; el antiguo *Unificar exposición*),
*Aditiva con escalado* lo desplaza y lo escala a la dispersión de la toma base,
como hace Siril por defecto al apilar con rechazo. **Quitar el gradiente de
cada toma** ajusta antes de apilar un plano (un gradiente de primer orden, como
*subsky 1* de Siril) al cielo de cada toma y lo resta, manteniendo su nivel:
para la contaminación lumínica que cambia de una toma a otra, que la imagen
apilada ya no podría perder. Las estrellas y los objetos quedan fuera del
ajuste; en paisajes solo se corrige la región del cielo.

**Las listas de archivos:** cada grupo muestra sus archivos en una lista junto
a su nombre, así cientos de lights no necesitan desplazamiento. Elija ahí un
archivo para verlo en la vista previa; **Quitar** y **Usar como base** actúan
sobre ese archivo, **Vaciar** vacía todo el grupo.

**Los flats ruidosos** (demasiado pocos, o demasiado oscuros en un color, p. ej.
con una fuente de luz azul) se suavizan automáticamente; el registro lo indica,
y cuánto ruido tenían. Si no, su ruido se estamparía en cada toma y se
convertiría en finas rayas al desplazarse las estrellas.

**Archivos temporales:** no se escriben imágenes intermedias. Las tomas se
guardan en memoria o, si ocupan más de la mitad de la memoria libre, en un
archivo temporal en la carpeta de salida, que se borra en cuanto termina la
ejecución (ni siquiera es visible mientras corre). El registro dice cuál de los
dos. Si no hay sitio suficiente, la ejecución se detiene con un mensaje antes
de empezar: active **Medio tamaño** (una cuarta parte del espacio) o guarde la
salida en un disco con más espacio libre. Los masters (dark, bias, flat)
tampoco se guardan.

**Los darks, flats, bias y la imagen de primer plano** están plegados bajo
**Darks, flats, primer plano**, con el número de archivos en el título; el grupo
se abre solo cuando se añaden esos archivos. **Normalización** y **Quitar el
gradiente de cada toma** están plegados bajo **Igualar las tomas**, debajo de
los lights.

### 8.3 Ajustes

**Composición** y **Región del cielo** se muestran siempre; los demás ajustes están en **Avanzado ▸**.
| Ajuste | Qué hace |
|---|---|
| **Composición** | **Alinear estrellas**: las tomas se alinean con las estrellas y se combinan. **Acumulación** las promedia; **Seleccionar mejores píxeles** (por defecto) quita los valores atípicos (aviones, satélites); **Congelar suelo** alinea solo el cielo, así cielo y primer plano quedan nítidos (necesita una región del cielo); **Solo alinear** solo escribe las tomas alineadas. **Trazas estelares**: sin alinear, el cielo conserva el valor más brillante de cada píxel. **Desvanecer trazas**: **Aparición** (las trazas empiezan débiles, el efecto de movimiento de Sequator), **Desvanecimiento** o **Ambos extremos** (afinado como un cometa). **Rellenar huecos entre tomas**: las pausas cortas del intervalo de la cámara se rellenan siguiendo el movimiento medido de las estrellas, así las trazas son líneas continuas en vez de rayas. |
| **Región del cielo** | Dónde está el cielo. **Todo cielo**: toda la toma es cielo (sin primer plano, p. ej. tomas con telescopio o de cielo profundo). **Línea límite**: arrastre una línea a lo largo del horizonte. **Degradado**: la línea más una transición suave. **Máscara irregular**: pinte el cielo con el botón izquierdo, borre con el derecho; **Tamaño del pincel** (deslizador o rueda). **◎ Detectar cielo** pinta una primera máscara a partir del brillo y las estrellas – aproximada, así que revísela y corríjala con el pincel. El borde de la máscara se suaviza un poco, solo dentro del cielo, para que el primer plano no reciba nada del cielo (sin halos en el horizonte). **Mostrar estrellas detectadas** marca con círculos las estrellas que la última ejecución encontró en la toma mostrada. |
| **Sigma clipping** | Con qué rigor se quitan los valores atípicos (bajo / alto × σ). Lo habitual es 2–3; más bajo quita más pero deja más ruido. Necesita al menos 4 tomas, va mejor con 10+. |
| **Descarte de tomas** | Deja fuera las tomas claramente peores que la típica: nubes o rocío (estrellas más débiles), pocas estrellas, estrellas borrosas o alargadas (enfoque, viento, trípode golpeado). |
| **Conversión RAW** | Balance de blancos (cámara, media de la imagen, luz de día), interpolación cromática (AHD por defecto; DHT o AAHD suelen dar menos ruido de color a ISO alto) y **Medio tamaño** (4× menos píxeles, mucho más rápido). **Ignorar la orientación EXIF** apila los fotogramas tal como los registró el sensor en lugar de girarlos según la etiqueta del fotograma base: solo para un conjunto con etiquetas erróneas o mezcladas (p. ej. la cámara apuntando hacia arriba), y antes de dibujar una región de cielo. |
| **Reducir ruido dinámico** | Encuentra y quita píxeles calientes sin darks. |
| **Quitar los píxeles calientes** | Bajo la lista de tomas de luz, solo mientras no haya darks cargados (activado por defecto). Una medida de emergencia para tomas sin darks, bias ni flats: al alinear las tomas cada píxel caliente se convierte en un pequeño trazo de color. Lo que destaca en el mismo lugar en la mayoría de las tomas (las estrellas se mueven entre ellas) se quita de cada toma antes de apilar; el registro dice cuántos. Con darks no hace falta y no se usa. `panocli stack --no-hot-pixels` lo desactiva. |
| **Reducir efectos de distorsión** | Corrige la distorsión del objetivo que deja trazas cortas en las esquinas de secuencias largas: **Objetivo**, **Compleja** (gran angulares extremos, refracción cerca del horizonte) o **Auto**. |
| **Unir 4 píxeles** | Suma píxeles de 2×2: más brillo y menos ruido, mitad de ancho y alto. |
| **Timelapse** | Apila cada N tomas consecutivas en una, dando una secuencia numerada de tomas con poco ruido en una carpeta junto a la salida. |

### 8.4 Las vistas

La imagen se muestra siempre **tal como la tendrá el archivo**, y una línea bajo
los botones lo dice. Los datos lineales (una toma FITS o XISF, o un resultado
guardado como **Lineal**) se verían negros, por eso se aclaran: la casilla
**Aclarar solo en pantalla** lo quita y lo pone. El archivo nunca cambia por
ello.

- **Toma base**: la toma a la que se alinean las demás; aquí se dibuja la
  región del cielo. Elija un archivo en la lista de un grupo para verlo.
- **Resultado**: el apilado tras el posprocesado. Arrastre para desplazar,
  rueda para el zoom, **Ajustar** para verlo entero.
- **Informe de tomas**: un gráfico de cada medida por toma, cada una dividida
  por su mediana, para que destaque una toma mala (rojo = descartada, azul =
  la toma base); debajo, una línea por toma de estrellas: estrellas
  encontradas, tamaño de estrella (FWHM), elongación, nivel del cielo, luz
  (brillo de las estrellas frente a la toma base), error de alineación, si la
  toma se usó y por qué no. Bajo la tabla, el **registro del proceso**: cada
  paso de la ejecución, lo que hizo (calibración, región del cielo, tomas
  usadas, distorsión, relleno de huecos, primer plano, posprocesado) y cuánto
  tardó. **Haga clic en una toma** del gráfico o de la tabla para excluirla (o
  volver a incluirla), y luego otra vez en **▶ Iniciar**.

### 8.5 Posprocesado

El panel derecho se titula **Después del apilado**: sus pasos se
aplican en el orden en que aparecen. **Procesar el apilado** los aplica;
**Guardar solo los apilados en bruto** guarda solo los datos calibrados y
apilados, lineales, para Siril o PixInsight (con filtros, el apilado de cada
filtro por separado).

Se aplica al resultado apilado al instante; **▶ Iniciar** guarda con estos
ajustes, **⬇ Guardar resultado…** guarda de nuevo.

Tras un apilado completo aparecen arriba en el panel derecho **✎ Usar en Posprocesado** y **⇄ Usar en la unión de panorámicas**.

| Ajuste | Qué hace |
|---|---|
| **Extracción de fondo** | Resta un modelo suave del fondo del cielo (gradientes por contaminación lumínica, Luna, viñeteo); el cielo conserva su nivel medio. Para **Todo cielo** (cielo profundo) el **Modelo** puede ser **RBF**: una superficie flexible que pasa por cuadros de muestra del cielo y sigue varios resplandores o una esquina brillante, lo que un polinomio no puede; **Muestras por línea** (cuadros a lo largo del lado largo) y **Suavizado** fijan lo ajustada que va; **Tolerancia de la cuadrícula** fija cuánto puede destacar un cuadro antes de contar como objeto (más alto conserva más), y **Mostrar las muestras** las marca sobre el resultado (verde usada, rojo excluida). Las estrellas, galaxias, nebulosas y la Vía Láctea, y la zona de su alrededor, se excluyen de las muestras solas. Los paisajes (otras regiones de cielo) usan el **Polinomio** del **Grado** elegido. **Intensidad** (también en Posprocesado) fija cuánto del degradado encontrado se quita: con una gran nebulosa o galaxia que llena la imagen, el modelo toma parte de ella por fondo y la oscurece; una intensidad menor (p. ej. 50 %) conserva más. **Ojo de pez: solo dentro del círculo de imagen** (para un ojo de pez circular) mide el modelo solo dentro del círculo de imagen iluminado, encontrado automáticamente, y deja el exterior oscuro como está, para que las esquinas negras no lo doblen. |
| **Calibración de color** | **Auto**: deja el fondo del cielo gris neutro y la estrella media blanca. **Manual**: arrastre sobre el resultado **▭ Zona de fondo** en cielo vacío y **▭ Referencia blanca** sobre algo que deba ser blanco en promedio (un campo de estrellas, una galaxia, una estrella como el Sol); **Temperatura** y **Matiz** ajustan además. Sin zonas solo cuentan temperatura y matiz. |
| **Reducir ruido de color** | Quita los puntos y manchas de color: reducción de ruido por ondículas solo en las capas de color, el brillo queda exactamente igual. |
| **Contaminación lumínica** | **Cielo profundo**: quita un resplandor suave. **Irregular**: sigue el resplandor celda a celda (cúpulas de luz de ciudades en tomas gran angulares). **Fuerza** fija cuánto se quita. Corrija antes el viñeteo (flats), o empeorará. |
| **Realzar la luz de las estrellas** | Eleva las estrellas sobre el fondo del cielo sin aumentar su ruido. |
| **Brillo automático** | Pone el cielo en un nivel agradable sin quemar las estrellas más brillantes. |
| **Alto rango dinámico** | Comprime las estrellas brillantes y las luces en vez de recortarlas. |
| **Tono** | **curva sRGB** (como hace una cámara), **Estirado MTF** (punto negro, medios tonos, punto blanco; automático o a mano), **Estirado arcsinh** (factor de estirado; conserva los colores de las estrellas), **Estirado GHS** (hiperbólico generalizado: intensidad, intensidad local, punto de simetría) o **Lineal** (sin curva). En arcsinh y GHS el punto negro (y en GHS el punto de simetría) se miden en el fondo del cielo salvo que desmarque **Punto negro desde el fondo**. |
| **Espacio de color** | sRGB o Adobe RGB para la salida TIFF y JPEG, con el perfil de color correspondiente (ICC) en el archivo. |
| **Guardar: Lineal / Estirada** | **Lineal (para procesar)**: el archivo recibe la luz tal como se midió (tras extracción de fondo, calibración de color y brillo), para la pestaña Posprocesado, Siril o PixInsight; en visores normales se ve oscura, así que use FITS, XISF o TIFF. **Estirada (para ver)**: el archivo recibe la imagen tal como se muestra, lista para ver y compartir. Mientras no elija, FITS / XISF reciben datos lineales y TIFF / PNG / JPEG la imagen estirada. Cuando el archivo recibe datos lineales, **Alto rango dinámico**, **Tono** y **Espacio de color** están en gris: solo dan forma a un archivo estirado. |
| **⇄ Usar en la unión de panorámicas (panel)** | Añade el resultado guardado a la pestaña Unión de panorámicas, como un panel de una panorámica (ver 8.7). |

### 8.6 Proyectos

**⬇ Guardar proyecto…** escribe un archivo `.stackproj` con las listas de
archivos, la región del cielo y cada ajuste. **⇪ Abrir proyecto…** (o
`panostitch noche.stackproj`) lo recupera. Los archivos se encuentran por su
ruta completa, o de forma relativa al archivo de proyecto si se movió la
carpeta.

### 8.7 Panorámicas de paneles apilados

Una panorámica de la Vía Láctea con poco ruido: haga varias tomas en cada
posición de la panorámica (con solape entre posiciones) y luego:

1. Apile las tomas de la primera posición (Iniciar) y haga clic en
   **⇄ Usar en la unión de panorámicas (panel)**.
2. Sustituya las tomas de estrellas por las de la siguiente posición, dé un
   nombre nuevo a la salida, Iniciar, otra vez **⇄ Usar en la unión de
   panorámicas (panel)**; y así sucesivamente.
3. En la pestaña Unión de panorámicas, **▶ Ejecutar todos los pasos** une los
   paneles apilados.

Guarde cada panel como `.tif`; el mismo posprocesado para todos los paneles
mantiene iguales su brillo y sus colores.

### 8.8 Consejos

- Haga al menos 10–20 tomas de estrellas con los mismos ajustes, y 10–20
  darks justo después, sin mover la cámara.
- Fije la región del cielo con cuidado: los árboles y edificios contados como
  cielo se emborronan con la alineación. **◎ Detectar cielo** es un buen
  comienzo, no la última palabra.
- Mire el Informe de tomas tras una vista previa rápida: el gráfico muestra
  enseguida qué tomas son peores (nubes, viento, rocío).
- Use **Congelar suelo** cuando el primer plano importe, **Seleccionar mejores
  píxeles** cuando no.
- Para procesar en otros programas, guarde como `.fits` y active **Lineal
  (para procesar)**.
- Desde una terminal, `panocli stack` apila sin la ventana; `panocli stack
  --help` lista sus opciones (ver [Uso sin la ventana](#15-uso-sin-la-ventana)).

### 8.9 Filtros y banda estrecha (cámaras mono)

Una cámara mono toma el color a través de filtros: L, R, G, B o banda
estrecha Hα, OIII y SII. Añada toda la noche como lights (basta una carpeta):

- **Clasificación:** los archivos cuya cabecera FITS (IMAGETYP) o nombre dice
  *dark*, *flat*, *bias* o *flat dark* pasan solos a sus grupos.
- **Filtros:** cada light y cada flat toma su filtro de la cabecera (FILTER)
  o del nombre del archivo (…_OIII_…, …FILTER-Ha…). Bajo la lista de entrada,
  una línea por filtro muestra sus tomas y qué flats y darks recibe. Para
  fijar un filtro a mano, elija el archivo en la lista desplegable de su
  grupo y luego **Filtro de …** abajo (y **… para los otros … sin filtro**).
- **Nombres de filtro que el programa no conoce:** se lee una cabecera como
  *Ha 7nm* o *Antlia SII 3nm*; una rueda de filtros que solo escribe su
  posición (*FILTER = '1'*) muestra una línea naranja por posición, *FILTER
  «1»: 42 tomas*, donde elige su filtro una vez para todas.
- **Calibración por filtro:** la línea de cada filtro muestra de dónde vienen
  sus flats, darks, bias y flat darks, y cada uno es una elección: **Auto**
  (los suyos, tomados a través de él; si no, los que no tienen filtro),
  **Propios**, **Compartidos** (los que no tienen filtro), **los de otro
  filtro** (p. ej. un juego de flats tomado con L para todos los filtros) o
  **Ninguno**. Así funcionan ambos casos: flats por filtro o un juego para
  todos. Un filtro sin flats o darks se muestra en naranja. Los darks de
  varias exposiciones se eligen según la exposición de los lights.
- **Pocos fotogramas de un filtro:** un filtro con solo 2 o 3 fotogramas se
  promedia (rechazar valores atípicos necesita al menos 4 fotogramas); los
  demás se apilan como se haya elegido.

Con dos o más filtros, **Iniciar** apila cada filtro por separado (mono: un
tercio de la memoria y del tiempo), alinea los apilados entre sí por sus
estrellas (con Hα, si no L), los recorta al área que cubren todos (si no, los
bordes mostrarían franjas de color) y los combina. Cómo, lo fija el paso
**Combinar los filtros** a la derecha:

| Control | Qué hace |
|---|---|
| **Paleta** | **SHO** (la paleta Hubble: SII rojo, Hα verde, OIII azul), **HOO** (dos filtros, cerca de los colores reales), **HSO**, **HOS**, **OHS**; **RGB**, **LRGB** (brillo de L), **HaRGB** (Hα añadido al rojo), **HaLRGB**. Solo se ofrecen las paletas que los filtros permiten; una que no encaja se sustituye por otra que sí. |
| **Igualar los niveles de los filtros** | SII y OIII suelen ser varias veces más débiles que Hα; cada filtro se escala para que su señal brillante iguale. El factor hallado aparece junto al filtro (*auto ×2,40*). |
| **Intensidad** de cada filtro | Además: suba un filtro débil, modere uno fuerte. |
| **Reducir el verde** | El fuerte Hα del SHO cae en el verde; reducirlo vuelve la imagen dorada y azul. |
| **Reducir el magenta** | Limpia las estrellas magenta del SHO. |
| **Avanzado** | **Código**: tres letras cualesquiera para rojo, verde y azul (H, O, S, L, R, G, B); **Luminancia**: de los colores, del apilado L o sintética (todos los filtros); **Hα en el rojo**, **Hα en la luminancia**; **Recortar al área que cubren todos los filtros**; **Mezcla propia**: rojo, verde y azul, cada uno como mezcla ponderada de los filtros. |

El resultado sigue cada cambio al momento, sin volver a apilar. La
extracción de fondo se hace en cada filtro antes de combinarlos; la
calibración de color está desactivada para paletas de banda estrecha
(lucharía contra la paleta) y activada para RGB. Además de la imagen en
color se guarda el apilado de cada filtro, mono, alineado y recortado igual
(*nombre_Ha.fits*, *nombre_OIII.fits* …). Los apilados hechos en otro sitio se
combinan en la pestaña Posprocesado ([Combinar canales](#9-posprocesado)).

**Datos mono y con filtros.** El preajuste **Banda estrecha / mono
(telescopio)** fija toda la imagen como cielo, tomas que solo se desplazan y
giran (normalizadas entre sí), extracción de fondo RBF, sin calibración de
color, el estirado automático y una paleta que encaja con los filtros. En
cuanto los lights son mono o llevan filtros, se ocultan los ajustes que no
aplican: calibración de color, ruido de color y espacio de color con un solo
filtro mono (el resultado es gris), contaminación lumínica, la imagen de primer
plano y el timelapse (herramientas de paisaje), y el balance de blancos y el
demosaico cuando las tomas no son RAW de cámara. Ocultar no desactiva nada, y
un ajuste en uso sigue visible; **Mostrar todo** (arriba en el panel derecho)
lo devuelve todo.

---

## 9. Posprocesado

La pestaña **Posprocesado** hace los últimos
pasos sobre una imagen apilada o unida, para que no necesite otro programa:
girar y recortar, estirar datos lineales, balance de blancos, luz, curvas,
color, ruido, estrellas, enfoque y guardar al tamaño que quiera.
**Cargar una imagen:** **Abrir…** (Ctrl+O) o escriba una ruta y pulse Intro;
**✎ Usar en Posprocesado** en la pestaña Apilado de estrellas; o
**✎ Posprocesar** en la unión de panorámicas tras guardar una panorámica. Los
archivos FITS y XISF se tratan como datos lineales y empiezan con el estirado
automático; JPEG, TIFF y PNG se tratan como imágenes terminadas (sin estirado).
**Datos lineales (hay que estirar)** cambia esto a mano.

La vista previa trabaja sobre una copia de 2000 px como máximo, así sigue a los
deslizadores casi al instante. **⬇ Guardar** procesa la imagen completa en
segundo plano con exactamente los mismos ajustes; los valores que mide el
programa (estirado automático, fondo neutro) se toman de la vista previa, así
el archivo guardado se ve como la vista previa.

Los pasos siempre se ejecutan en este orden, de arriba abajo a la izquierda:

| Sección | Qué hace |
|---|---|
| **Girar y recortar** | ⟲ ⟳ cuartos de vuelta, **Espejo**, **Girar (°)** con cualquier ángulo (fino cerca de 0°, como guiñada/cabeceo/alabeo en la unión), **Quitar las esquinas vacías** tras girar, recorte por cada lado o recorte a una forma (3:2, 4:3, 16:9, 4:5, 1:1, 2:1). |
| **Ojo de pez** | Para un ojo de pez circular. **◯ Buscar el círculo** encuentra el círculo de imagen iluminado (esquinas oscuras alrededor); **✎ Dibujar el círculo**: pulse en el centro del círculo y arrastre hasta su borde. Un contorno amarillo lo muestra. Fuera del círculo no se aplica ninguna máscara ni aspecto, y la extracción de fondo, la calibración de color y el estirado automático miden solo dentro, para que las esquinas negras no los estropeen. **Negro fuera del círculo** pone el resto en negro (ruido, resplandor, el borde del objetivo). **Desactivado** vuelve a aplicarlo todo a toda la imagen. |
| **Estirado** (datos lineales) | Primero **Extracción de fondo** y **Calibración de color** (ambas opcionales, sobre los datos lineales), luego el método de estirado (abajo). La extracción de fondo tiene dos modelos: **Polinomio**, una superficie suave para paisajes, y **RBF**, una superficie flexible a través de muestras por toda la imagen que sigue la contaminación lumínica desigual, para imágenes que son todo cielo (cielo profundo, o un ojo de pez en modo ojo de pez). |
| **Balance de blancos** | Sobre luz lineal, antes del estirado. **◎ Muestrear gris** y luego arrastre un rectángulo sobre algo que deba ser neutro (fondo del cielo, una nube): los multiplicadores de color se fijan a partir de ello. **Fondo neutro** vuelve gris la mitad más oscura. **Temperatura** y **Matiz** (−100 … 100) corrigen dominantes de leves a severas: la temperatura sigue los colores de la luz desde 2000 K (farolas de sodio, en −100) hasta 25 000 K (en 100). Marque **K** para ajustarla en kelvin: el color de la luz para la que se corrige la imagen, p. ej. 3200 K neutraliza la luz de bombillas incandescentes y 6500 K no cambia nada (la elección vale para todas las pestañas). A las imágenes terminadas se les quita su curva sRGB para esto y se les devuelve, así el balance es correcto en todos los brillos. |
| **Luz** | **Exposición (EV)**, **Contraste**, **Luces** (en torno al 75 %), **Medios tonos** (50 %), **Sombras** (25 %), **Blancos** y **Negros** (los extremos), como en los editores de fotos. **Textura** resalta la estructura fina (roca, hierba, el grano de la Vía Láctea) o la suaviza; **Claridad** ajusta el contraste de las formas mayores en los medios tonos (bandas de polvo, nubes); **Eliminar neblina** quita la neblina y el resplandor de la contaminación lumínica, o añade neblina si se baja. Los valores fuertes oscurecen mucho la neblina fina: revise después el color del cielo. **Textura**, **Claridad** y **Eliminar neblina** están plegados en *Textura, claridad, eliminar neblina* (• cuando se usan). |
| **Curvas** | Una curva para todos los colores (**RGB**) y una para cada uno: **Rojo**, **Verde**, **Azul**. Clic para añadir un punto, arrastrar para moverlo, clic derecho para quitarlo. El histograma tras la curva es de lo que entra en ella. Un • marca las curvas que cambió. |
| **Color** | **Saturación** (0 = blanco y negro) e **Intensidad** (los colores apagados más que los fuertes). |
| **Mezclador de color** (en Color) | **Tono**, **Saturación** y **Brillo** de ocho colores, cada uno por separado: rojo, naranja, amarillo, verde, aguamarina, azul, morado, magenta; **Todo** muestra los tres uno debajo de otro. El carril de cada deslizador muestra lo que hace con su color. Los colores vecinos se funden entre sí, así que no aparecen bordes en el cielo. **◎ Elegir en la imagen** y después arrastre hacia arriba o hacia abajo sobre un color de la imagen: se mueven los deslizadores de los colores que hay ahí. Las zonas casi grises no se tocan, porque el color de un cielo oscuro es sobre todo ruido. Con la **Saturación** a 0, los deslizadores de brillo fijan lo claro que sale cada color en blanco y negro. Un azul más oscuro y saturado da profundidad a un cielo de día; un naranja menos saturado calma el resplandor de las farolas. |
| **Detalle** | **Reducción de ruido** (suaviza zonas lisas, conserva bordes y estrellas), **Ruido de color**, **Reducción de estrellas** (estrellas más pequeñas), **Enfocar** (0–5) y su radio (0,5–10 px). Los radios están en píxeles de la imagen completa, así la vista previa coincide con el resultado guardado. |
| **Cielo y primer plano** | Aspectos propios para el cielo y el primer plano, encima de todo lo anterior, mediante una máscara (ver abajo). Las **Máscaras 3**, **4** y **5** añaden aspectos propios donde las pinte. **✚ Máscara** las añade de una en una (una en uso se muestra siempre). |

**Métodos de estirado:**

| Método | Uso |
|---|---|
| **Desactivado** | La imagen ya está terminada. |
| **curva sRGB** | Como haría una cámara: para datos lineales que solo necesitan la gamma normal. |
| **MTF, automático** | Punto negro justo bajo el fondo del cielo, medios tonos para que el fondo quede con el brillo de **Fondo** (como el AutoStretch de Siril / el STF de PixInsight). **Cada color por separado** (por defecto) mide rojo, verde y azul por separado, para que la dominante de color de un apilado de cámara no oculte la imagen; los datos en sí no cambian. **Auto → manual** sigue a mano desde los valores medidos. |
| **MTF, manual** | Punto negro, medios tonos y punto blanco (función de transferencia de medios tonos). |
| **Arcsinh** | Seno hiperbólico inverso: estirado fuerte que conserva los colores de las estrellas. **Factor de estirado** 1–10000; los apilados profundos con fondo débil necesitan varios miles. |
| **Hiperbólico generalizado (GHS)** | **Estirado ln(D+1)** (fuerza), **Intensidad local b** (cuánto se concentra el estirado alrededor del punto de simetría), **Punto de simetría** (donde el estirado es más fuerte: póngalo en el fondo del cielo), **Proteger sombras** y **Proteger luces** (recta por debajo / por encima de ellos). |

Para Arcsinh y GHS: **Inversa** usa la curva inversa (comprime en vez de
estirar, p. ej. para deshacer un estirado demasiado fuerte); **Conservar
colores de estrellas** estira el brillo y conserva el color de cada píxel
(desactivado: cada color por separado, cielo más saturado, estrellas más
pálidas); **Puntos del fondo** pone el punto negro justo bajo el fondo del
color más oscuro y, en GHS, el punto de simetría sobre el fondo.

**Vista** (sobre la vista previa) solo cambia cómo se muestra la vista
previa, nunca la imagen guardada, como los modos de visualización de Siril:
**Lineal (como se guarda)**, **Logaritmo**, **Raíz cuadrada**, **Al cuadrado**,
**Asinh**, **AutoStretch**, **Ecualización del histograma**. Útil para mirar en
las sombras o revisar el fondo sin cambiar nada. Mientras no sea Lineal se
muestra «solo vista». En modo Noche, cuando el archivo reciba datos lineales (**Lineal (para procesar)** y FITS, XISF o TIFF), una línea naranja bajo el estado lo dice: el archivo solo recibe el giro y el recorte, el fondo, la calibración de color y el balance de blancos, mientras la vista previa muestra el aspecto final.

**◐ Comparar** (manténgalo pulsado, o mantenga B) muestra el punto de partida:
girado, recortado y estirado, nada más.

**Guardar** (abajo a la derecha, siempre visible): el nombre del archivo (también
una ruta completa), su tipo y **Carpeta…**, una frase sobre lo que tendrá el
archivo con su tamaño en píxeles, **⬇ Guardar** y **Guardar como…**. Si la imagen
ha cambiado desde entonces, ahí aparece *cambiado desde que se guardó*. Encima,
**Tamaño del archivo**: **Tamaño** (completo, o un lado mayor como 2048 px para
foros), **Calidad JPEG** y los datos de la cámara. La memoria que necesita el
guardado se ve al dejar el ratón sobre **⬇ Guardar**; una línea naranja avisa si
no alcanza. FITS / XISF reciben la imagen terminada (estirada) en coma flotante
de 32 bits.

**Mantener ajustes para la siguiente imagen** (izquierda) da a varias imágenes
el mismo aspecto, p. ej. los paneles de una panorámica.

| Tecla | Acción |
|---|---|
| Ctrl+O | Abrir una imagen |
| Ctrl+S | Guardar (con el nombre de archivo mostrado) |
| Ctrl+Mayús+S | Guardar como… |
| F | Ajustar la vista previa |
| B (mantener) | Comparar con el punto de partida |
| Ctrl+Z, Ctrl+Y | Deshacer, rehacer |

**Cielo y primer plano** (cerrado al principio): un paisaje bajo las estrellas
suele necesitar tratar los dos de forma distinta, p. ej. menos ruido y
estrellas más pequeñas en el cielo, un primer plano más claro y cálido. La
máscara funciona como una máscara de capa en GIMP o Photoshop: cada punto
puede ser cualquier cosa desde primer plano (0), pasando por gris (los dos
aspectos mezclados), hasta cielo (1). Píntela con **✎ Pintar** (botón
izquierdo = hacia cielo, derecho = hacia primer plano, rueda = tamaño del
pincel) o deje que **◎ Detectar cielo** la encuentre (cielo arriba; corríjala
con el pincel; para un ojo de pez circular use **◯ Círculo de ojo de pez**,
capítulo 10), con **Todo cielo**, **Invertir** y **Vaciar** para empezar de
nuevo. El pincel tiene **tamaño**, **suavidad** (qué parte de su radio se
desvanece: 0 = borde duro, 100 = suave desde el centro; el círculo interior
del contorno muestra el núcleo duro) y **fuerza** (cuánto mueve un trazo la
máscara: al 50 % un trazo deja el primer plano medio cielo; repasar el mismo
sitio en un mismo trazo no se suma, un trazo nuevo sí). Con trazos suaves y
débiles se mezclan los aspectos donde cielo y tierra se unen poco a poco,
p. ej. un resplandor sobre el horizonte. Luego elija **Cielo** o **Primer
plano** y ajuste su luz, temperatura, color y detalle. **Mostrar máscara**
tiñe el cielo de azul, el primer plano de naranja y los grises intermedios
mezclados (siempre visible al pintar). La máscara está sobre la propia imagen,
así se queda en su sitio al girar o recortar. El archivo guardado recibe los
mismos aspectos; un • tras el nombre de la sección indica que están en uso.

Las **máscaras 3, 4 y 5** (en la misma sección, junto a Cielo y Primer plano) están vacías al principio y no cubren nada hasta que las pinte. **✚ Máscara** las añade de una en una (una en uso se muestra siempre). Cada una tiene su propio aspecto, aplicado además de los aspectos de toda la toma, del cielo y del primer plano, solo donde está pintada: p. ej. para corregir un mal degradado en el horizonte o aclarar un árbol. Elija la máscara en **Ajustar:**, píntela con el mismo pincel (botón izquierdo = donde se aplica su aspecto, derecho = borrar) y ajuste su aspecto; **Rellenar** cubre toda la imagen, **Vaciar** la vacía. **Mostrar máscara** tiñe la máscara 3 de magenta, la 4 de verde y la 5 de rojo. En modo ojo de pez no se aplica ninguna máscara fuera del círculo.

**↶** (deshacer) y **↷** (rehacer) (Ctrl+Z, Ctrl+Y o Ctrl+Mayús+Z) van hacia atrás
y hacia delante por los cambios; arrastrar un deslizador o un trazo de pincel
cuenta como un paso, y la ayuda emergente del botón dice qué deshace.

**✂ Recortar** recorta sobre la imagen: se muestra la imagen entera con un
marco; arrastre para dibujar un marco nuevo, arrastre sus bordes o esquinas
para ajustarlo, arrastre dentro para moverlo. Haga clic en **✂ Recorte:
hecho** para ver el resultado. Los botones de forma y los deslizadores de
recorte de **Girar y recortar** fijan el mismo marco.

**Preajustes** (arriba, bajo la imagen): escriba un nombre y **Guardar** para
conservar el aspecto actual: estirado, balance de blancos, luz, curvas, color,
detalle y los aspectos de cielo y primer plano, pero no el giro, el recorte
ni el tamaño de exportación (pertenecen a una imagen). **Preajuste** aplica un
aspecto guardado a la imagen abierta (Ctrl+Z lo deshace); **Borrar** quita el
preajuste cuyo nombre está escrito. Los preajustes se guardan en la carpeta de
ajustes (`presets`).

La **reducción de ruido** trabaja con ondículas: la imagen se separa en capas
de detalle fino a grueso, y en cada una se reducen las pequeñas oscilaciones
del ruido mientras las estrellas, bordes y estructuras se quedan. El ruido se
mide zona por zona, así que funciona igual en imágenes lineales y estiradas.
**Reducción de ruido** trata el brillo, **Ruido de color** solo el color (el
brillo queda exactamente igual).

**Guardar lineal.** Cuando la imagen es lineal (hay un estirado elegido),
**Lineal (para procesar)** bajo el nombre de archivo guarda solo los pasos
lineales: girar y recortar, extracción de fondo, calibración de color y balance
de blancos, para seguir procesando en otro programa. **Estirada (para ver)**
guarda todo tal como se muestra.

**Combinar canales** (modo Noche, arriba a la izquierda) combina apilados
mono de varios filtros hechos aquí o en otro programa (FITS, XISF, TIFF):
**Añadir apilados…**, revise el filtro de cada uno (se lee de la cabecera o
del nombre) y luego **◐ Combinar**. Se alinean por sus estrellas, se recortan
al área común y la imagen en color se abre como datos lineales, de modo que
todos los pasos de abajo actúan sobre ella. La paleta, las intensidades y
Avanzado son los de la pestaña Apilado de estrellas
([8.9](#89-filtros-y-banda-estrecha-cámaras-mono)); un cambio vuelve a
combinar la imagen y conserva los demás ajustes.

---

## 10. Timelapse

La pestaña **Timelapse** hace un vídeo a
partir de una secuencia de tomas: un paisaje bajo el cielo nocturno tomado
desde un trípode, con el cielo girando sobre un primer plano quieto. Un zoom
lento o un movimiento tipo slider a través de la toma pueden darle movimiento
de cámara.

**Proyectos:** **⬇ Guardar proyecto…** guarda las tomas, los aspectos, la
máscara (y el círculo de ojo de pez) y cada ajuste de vídeo en un archivo
`.tlproj`; **⇪ Abrir proyecto…** (Ctrl+O) lo recupera todo, también si la
carpeta se movió. Ctrl+S guarda directamente en el proyecto abierto. «Partir
del aspecto de la pestaña Posprocesado» se guarda como interruptor: usa la
imagen abierta en ese momento en Posprocesado.

**Tomas:** añada archivos o una carpeta; se reproducen en orden de nombre de
archivo (numeración de la cámara). Haga clic en una para mostrarla en el
centro; ◀ ▶ las recorren. Con tomas RAW, **RAW con** elige cómo se leen:
**integrado (rápido)** (por defecto) es rápido y trata todas las tomas igual;
**rawtherapee** aplica las ediciones guardadas en los archivos `.pp3` de
RawTherapee junto a las tomas, pero tarda varios segundos por toma (unas diez
veces más); **auto** usa RawTherapee solo para las tomas que tienen un archivo
`.pp3`. La pestaña dice cuántas tomas tienen uno. RawTherapee escribe un
`.pp3` para cada foto abierta en su navegador de archivos, así que tener uno
no significa que la foto se editara.

**Fotograma y Vista previa del vídeo** (sobre la imagen): **Fotograma** muestra la
toma elegida, para el aspecto, la máscara y la limpieza. **Vista previa del
vídeo** muestra el vídeo tal como quedará: la forma, el movimiento de cámara, el
deflicker y el aspecto (no la limpieza). **▶ Reproducir** (Espacio) lo
reproduce. Primero las tomas se leen una vez, en pequeño y en segundo plano:
unos 45 segundos para 300 tomas RAW (24 MP) en un PC de sobremesa. Después, los
cambios del aspecto, del deflicker y del movimiento de cámara se ven al
instante.

**Cortar los extremos y omitir tomas** (bajo la imagen): la franja muestra todas
las tomas de la secuencia; haga clic o arrastre para ir a una. **⇤ Empezar
aquí** y **Terminar aquí ⇥** omiten todo lo anterior o posterior a la toma
elegida, p. ej. usted preparando la cámara. **Omitir** quita una sola toma,
p. ej. con una linterna, y **Usar todos** las recupera todas. Las tomas omitidas
aparecen tachadas en la lista y sombreadas en la franja; sus archivos no se
tocan y el proyecto las recuerda. La línea fina de la franja es el brillo de las
tomas originales, la gruesa el que queda tras el deflicker, para que vea lo que
hace.

| Tecla | |
|---|---|
| Espacio | Reproducir o pausar |
| ← → | Toma anterior, siguiente |
| Inicio, Fin | Primera, última toma |
| I, O | Empezar aquí, terminar aquí |
| X | Omitir esta toma o volver a usarla |
| F | Toda la toma a la vista |

**Aspecto:** los mismos deslizadores de luz y color que en Posprocesado
(exposición, contraste, luces, medios tonos, sombras, blancos, negros,
temperatura, matiz, saturación, intensidad, mezclador de color), ajustados por separado para
**Toda la toma**, el **Cielo** y el **Primer plano**. Cielo y primer plano van
encima del aspecto de toda la toma, solo dentro de su parte de la máscara; •
marca las partes que cambió. La toma seleccionada muestra el aspecto
(**Mostrar el aspecto**; desactivado muestra la toma tal cual). El deflicker y
el movimiento de cámara se ven en la **Vista previa del vídeo**. Las **Máscaras 3**, **4** y **5** añaden aspectos propios donde las pinte (vacías al principio), p. ej. para corregir un degradado en el horizonte; **Mostrar máscara** las tiñe de magenta, verde y rojo. **✚ Máscara** las añade de una en una (una en uso se muestra siempre).

**Máscara:** como en Posprocesado (capítulo 9): **✎ Pintar**, **◎ Detectar
cielo**, **Todo cielo**, **Invertir**, **Vaciar**, el tamaño, la suavidad y la
fuerza del pincel, **Mostrar máscara**. Una máscara sirve para todas las tomas, porque en trípode el primer
plano no se mueve.

Para un timelapse de todo el cielo con un ojo de pez circular apuntando
arriba, **◯ Círculo de ojo de pez** encuentra el círculo de imagen iluminado y
hace del cielo un disco en su centro; el anillo de fuera (horizonte, árboles,
luces) es primer plano. **Círculo del cielo** fija qué parte del radio del
círculo es cielo, y **Borde del círculo** (% de su radio) convierte el borde
en un degradado radial. Corrija el resto con el pincel, p. ej. un
telescopio o una persona que entre en el cielo.

**Vídeo:**

| Ajuste | Qué hace |
|---|---|
| **Deflicker** | Iguala los saltos de brillo y color entre tomas (pasos de exposición, luz cambiante, el balance de blancos de la cámara). **Suave** compara cada toma con sus vecinas (**Suavizado**, en tomas); **Fuerte** usa el triple. Los cambios lentos como el crepúsculo se mantienen. **También el color** iguala cada color por separado; **Por regiones** lo hace en una rejilla gruesa sobre la toma, así los cambios a gran escala en una parte (contaminación lumínica, una luz que pasa, el amanecer por un lado) se igualan donde ocurren. Ambos funcionan con objetivos normales y ojos de pez. La medición lee cada toma una vez más. |
| **Partir del aspecto de la pestaña Posprocesado** | Cada toma recibe primero los ajustes de la imagen abierta en Posprocesado (estirado, balance de blancos, luz, curvas, color, detalle; no su giro ni recorte), luego el aspecto ajustado aquí. Los valores medidos por el estirado automático vienen de la primera toma y sirven para todas, así el vídeo no parpadea. |
| **Movimiento de slider** | Como si la cámara fuera sobre un slider motorizado: el vídeo muestra una parte de la toma ese porcentaje más pequeña (hasta el 20 %) y la mueve por la toma, **Izquierda → derecha**, **Derecha → izquierda**, **Arriba** o **Abajo**. El movimiento es suave, no a saltos de píxel entero. |
| **Zoom lento** | Acerca lentamente durante todo el vídeo; se puede combinar con el movimiento de slider. |
| **Arrancar y parar suavemente** | El movimiento y el zoom aceleran al principio y frenan al final; desactivado: la misma velocidad todo el tiempo. La vista previa marca dónde empieza el vídeo (claro) y dónde termina (tenue). |

**Limpieza** (bajo Vídeo, en modo Noche): cada toma se compara con sus vecinas,
así que las tomas deben seguirse a un ritmo constante.

| Ajuste | Qué hace |
|---|---|
| **Quitar los píxeles calientes** | Puntos brillantes en el mismo sitio en todas las tomas. Las estrellas se mueven, así que se conservan. |
| **Quitar satélites, aviones y meteoros** | Lo que brilla en el cielo en una sola toma se sustituye con las tomas anterior y posterior, alineadas con las estrellas. Los trazos que siguen en el mismo sitio en la toma siguiente pueden quedar. También quita los meteoros: no lo active si quiere conservarlos. |
| **Suavizar el cielo** | Promedia el cielo de 3–9 tomas alineadas con las estrellas: menos ruido, menos centelleo. |
| **Suavizar el primer plano** | Promedia el primer plano inmóvil de 3–9 tomas: menos ruido. |

**Mostrar en el fotograma elegido** lee las tomas vecinas y muestra el resultado
en unos segundos; desmárquelo para comparar. El cielo y el primer plano salen de
la máscara; sin ella se detectan solos. Con la limpieza el vídeo tarda más en
crearse.

**Salida:**

| Ajuste | Qué hace |
|---|---|
| **Formato** | **MP4** (H.264) y **WebM** (VP9) se hacen con ffmpeg. Instálelo (ffmpeg.org; Windows: `winget install ffmpeg`; Linux: el gestor de paquetes; macOS: Homebrew) o póngalo junto al programa; la pestaña dice dónde lo encontró. **GIF animado** e **Imágenes numeradas** (TIFF o PNG de 16 bits, JPEG) no necesitan nada más. Los GIF de campos de estrellas son grandes (aprox. 1 MB por toma en 720p; MP4 es 5–10 veces más pequeño), así que van bien para clips cortos. |
| **Fotogramas por segundo** | 12–60 fotogramas por segundo. |
| **Resolución** | Como las tomas, 4K, 1440p, 1080p o 720p; nunca se amplía. Hasta 1080p, los RAW se leen a medio tamaño, lo que es más rápido y sigue siendo bastante nítido. |
| **Forma** | La forma del vídeo; la toma se recorta a ella y la vista previa marca el recorte. **Como las tomas** (sin recorte), **16:9**, **3:2** y **4:3** (siguen la orientación de las tomas), **1:1 cuadrado** (todo el círculo de un ojo de pez de todo el cielo) o **9:16 vertical** (móviles). En 1080p: 1920 × 1080, 1620 × 1080, 1440 × 1080, 1080 × 1080 y 1080 × 1920. Con un círculo de ojo de pez, la pestaña avisa cuando una forma corta parte del cielo. Con tomas de un ojo de pez circular, la forma se pone sola en 1:1 hasta que elija otra. |
| **Calidad** | Para MP4, WebM e imágenes JPEG: más alta = mejor imagen, archivo más grande. |
| **Reproducir hacia delante y luego hacia atrás** | Las tomas otra vez al revés al final, así el vídeo hace un bucle suave. |
| **Mantener la última toma** | Mantiene la última toma unos segundos. |

Bajo los ajustes: cuántas tomas, cuánto dura el vídeo y su tamaño en píxeles.
**▶ Crear vídeo** queda siempre a la vista abajo a la derecha. Trabaja en segundo plano, hasta ocho tomas a la vez (menos
cuando falta memoria), con una barra de progreso (tiempo transcurrido y
restante) y **✖ Cancelar** (no se guarda nada). Después un informe muestra las
tomas, el tamaño del vídeo, los fotogramas por segundo y la duración, el
tiempo empleado y el archivo con su tamaño, o qué salió mal. Por ejemplo, 69
tomas RAW (24 MP) se convirtieron en un MP4 de 1080p con deflicker en
aproximadamente medio minuto en un PC de sobremesa.

---

## 11. Archivos RAW

Compatibles: **Canon CR2 y CR3, Nikon NEF y NRW, Sony ARW y SRF, DNG, Fuji
RAF, Olympus ORF, Panasonic RW2, Pentax PEF, Samsung SRW**, y otros. La
compatibilidad exacta de cámaras depende del decodificador; el integrado
conoce la mayoría de cámaras de las dos últimas décadas, LibRaw (si está
instalado) unas 1250.

**RAW con** elige el decodificador:

| Opción | Decodificador | Carácter |
|---|---|---|
| **auto** | el primero que funcione, en el orden de abajo; RawTherapee primero si la foto tiene un archivo `.pp3` | recomendado |
| **built-in** | el decodificador propio del programa | siempre disponible, rápido; revelado neutro con los colores y el balance de blancos de la cámara y sin aclarado automático, así todas las tomas mantienen la misma exposición |
| **libraw** | `dcraw_emu` (LibRaw) | parecido al integrado; para cámaras que el integrado no conoce |
| **rawtherapee** | `rawtherapee-cli` | **usa sus ediciones de RawTherapee** guardadas en `foto.NEF.pp3`; si no, el aspecto por defecto de RawTherapee |
| **darktable** | `darktable-cli` | el revelado por defecto de darktable (con corrección de objetivo si la hay); el más lento |
| **dcraw** | `dcraw` | de reserva; no lee CR3 |

Solo el integrado está siempre disponible; los demás aparecen cuando el
programa correspondiente está instalado en su ordenador. El apilado de
estrellas necesita datos lineales, así que solo usa built-in, libraw o dcraw.

Los decodificadores externos escriben una imagen de 16 bits en una carpeta
temporal que se borra después. No se escribe nada junto a sus fotos.

**Consejo:** para colores coherentes en toda la panorámica, use las mismas
ediciones (el mismo perfil `.pp3`) para todas las tomas, o use **built-in** y
corrija los colores después.

---

## 12. Archivos FITS (astronomía)

Los archivos que terminan en **`.fits`, `.fit` o `.fts`** se leen directamente,
sin software adicional. Compatibles:

| Contenido | Ejemplos | Cómo se leen |
|---|---|---|
| **Enteros de 8, 16, 32 y 64 bits, coma flotante de 32 y 64 bits** | capturas de cámara, resultados de apilado | escalados a 0…1 (16 bits sin signo: 0…65535) |
| **Color (3 planos)** | resultados apilados de Siril, PixInsight, DSS | como RGB |
| **Mono** | cámaras monocromas, filtros sueltos | como gris |
| **RAW de cámara a color (Bayer)** | tomas de ZWO, ToupTek, QHY… con cabecera `BAYERPAT` (RGGB, BGGR, GRBG, GBRG) | debayerizadas; con **RAW a medio tamaño** un píxel de color por celda de 2×2 (rápido, limpio), si no interpoladas a tamaño completo |
| **Orden de filas** | `ROWORDER` = `TOP-DOWN` o `BOTTOM-UP` (lo habitual en FITS) | la imagen se muestra del derecho |

No compatibles: **archivos comprimidos por teselas (`.fz`)**. Descomprímalos
antes, p. ej. con `funpack`. Las partes extra de un archivo (tablas, perfiles
ICC) se ignoran; se usa la primera imagen.

**Notas para mosaicos de cielo profundo:**

- Use el preajuste **mosaico de cielo profundo**. Las teselas de telescopio
  solo se desplazan y giran (rotación de campo), que es exactamente lo que
  describe el modelo de *semejanza*.
- **Las teselas apiladas y calibradas** se unen mejor. Las tomas cortas
  sueltas tienen pocas estrellas visibles y mucho ruido.
- Las tomas RAW de cámaras a color no tienen balance de blancos, así que se ven
  verdes; el estirado no cambia el balance de color.
- Guarde como **FITS** para seguir procesando (extracción de fondo,
  calibración de color, estirado final) en Siril o PixInsight. La salida FITS
  conserva los valores lineales.

**Matriz de filtros de color.** Las tomas de cámaras astronómicas en color se
debayerizan según el patrón que indica su cabecera (BAYERPAT). En Apilado de
estrellas, **Conversión RAW** (Avanzado) → **Matriz de filtros de color (FITS
/ XISF)** lo fija a mano: **Del archivo**, un patrón (RGGB, BGGR, GRBG, GBRG)
para archivos sin él, o **Mono (sin debayer)** para una cámara mono cuyos
archivos indiquen uno. **Medio tamaño** debayeriza como superpíxeles: un
píxel de color por cada 2×2, sin interpolación. Las imágenes mono se guardan
como un solo plano en FITS y XISF.

---

## 13. Guardar

Haga clic en **⬇ Guardar panorámica…** y elija un nombre de archivo. El tipo
de archivo sigue la extensión:

| Extensión | Resultado |
|---|---|
| `.tif` / `.tiff` | 16 bits por canal, lo mejor para editar después; se guarda **tal como se ve** (con exposición y estirado) |
| `.png` | 16 bits por canal; tal como se ve |
| `.jpg` | 8 bits por canal, archivo más pequeño; tal como se ve |
| `.fits` / `.fit` / `.fts` | coma flotante de 32 bits, tres planos de color; **lineal** (con exposición y factores de brillo, pero **sin estirado** ni recorte), para software de astronomía |

**Formato** (sobre **Tamaño de salida**) elige el tipo. **automático** sigue a
las fotos y muestra lo que elige: JPEG si todas las fotos son JPEG (móviles),
FITS o XISF si todas las imágenes lo son, si no TIFF de 16 bits. El diálogo de
guardar ofrece los mismos tipos (en Windows en *Tipo*); un nombre escrito sin
tipo recibe el elegido.

**Tamaño de salida** (sobre el botón de guardar) fija el tamaño de la
panorámica guardada, en % de la resolución completa de la cámara; la línea de
debajo muestra el tamaño en píxeles (tras una vista previa). Los botones ¼, ½
y completo son atajos (**Tamaño de salida 2×** está en el paso 4, en **Avanzado**). El 100 % conserva todo el detalle; los RAW cargados
con **RAW a medio tamaño** se vuelven a leer a tamaño completo al guardar, lo
que lleva más tiempo y memoria. El 50 % o el 25 % dan un archivo más pequeño
rápidamente; por encima del 100 % se amplía (sin detalle nuevo). Por debajo del 100 %, cada píxel de la panorámica es la media de los píxeles de las fotos que cubre, así que una panorámica más pequeña también tiene menos ruido, no solo es más pequeña. Pero una vista Mercator o cilíndrica amplía el cielo hacia arriba: en lo alto las fotos se muestran a su tamaño o mayores incluso al 25–50 %, así que allí el cielo no queda más suave.

Cuando partes del panorama quedarían ampliadas por encima de los píxeles de la
cámara (más de 1,25×, en más del 2 % de la superficie), una línea naranja ⚠
bajo el tamaño dice cuánto: más suaves y con más ruido allí, y un archivo más
grande sin más detalle. Ayuda un tamaño menor; para un panorama hasta el cénit,
la proyección estereográfica u ojo de pez amplía la parte alta del cielo mucho
menos que Mercator, cilíndrica o esférica.

Bajo el tamaño, una estimación muestra cuánta memoria necesita el guardado y
cuánto puede ocupar el archivo, junto a lo que hay libre. Se vuelve naranja
(⚠) cuando no cabe; pase el ratón por encima para ver qué hacer. Entonces el
guardado se niega con el mismo consejo en lugar de llenar la memoria, lo que
haría que todo el ordenador dejara de responder. La carga se detiene antes, con
un mensaje, cuando la memoria está casi llena.

Una panorámica grande se renderiza en franjas de filas cuando no cabe de una
vez en la memoria; la línea de estado cuenta entonces las franjas. Solo la
panorámica terminada se guarda entera, en el formato del archivo (3 bytes por
píxel para JPEG, 6 para TIFF y PNG de 16 bits), y las fotos leídas de nuevo a
tamaño completo se guardan en media precisión. Así, un TIFF de 16 bits de
20 000 × 8000 px necesita alrededor de 1 GB más una franja y las fotos, donde
antes necesitaba unos 8 GB. Con la fusión **inteligente** cada franja se
renderiza con algo de solape, así que las franjas se unen sin un escalón
visible. El guardado nunca usa más del 85 % de la memoria.

Se rechazan las panorámicas de más de 60 000 px de ancho o alto. Casi siempre
significa que un par está mal emparejado o que la proyección no es adecuada;
pruebe cilíndrica o esférica.

Mientras la unión trabaja, la línea de estado muestra el tiempo transcurrido.
Tras guardar, un pequeño **informe** bajo el botón de guardar lo resume:
cuántas fotos hay en la panorámica (y cuántas no emparejaron), el tiempo de
unión (carga, emparejado y vistas previas desde que se añadió la primera foto),
el tiempo de guardado, el tamaño en píxeles y el archivo con su tamaño, o el
error si el guardado falló. × lo cierra.

**Lineal o estirada.** Sobre **Guardar panorámica…**, **Lineal (para
procesar)** guarda la panorámica sin estirado (con exposición y factores de
brillo), para software de astronomía, y **Estirada (para ver)** tal como se
muestra. Mientras no elija, FITS y XISF son lineales y TIFF, PNG y JPEG
estirados. Los datos lineales necesitan muchos niveles: guárdelos como FITS,
XISF o TIFF, no como JPEG o PNG. Para JPEG y PNG no se muestra la elección: se guardan siempre como se ven.

**Lo que ve y lo que se guarda.** Un archivo lineal guarda la luz tal como se
midió: adecuado para seguir procesando, pero casi negro en los visores
corrientes. Para que la pantalla no engañe:

- **Vista: Como se guarda** (por defecto en Panorámica; Apilado de estrellas la muestra siempre) muestra lo
  que tendrá el archivo. Un archivo lineal se muestra aclarado solo en la
  pantalla; el archivo sigue lineal.
- Una línea bajo la imagen dice qué tendrá el archivo: la imagen estirada o los
  datos lineales.
- Las demás entradas de **Vista** (los modos de visualización de Siril) solo
  cambian la pantalla. Mientras una está elegida, la nota naranja **solo vista**
  queda a su lado.
- Cuando el archivo reciba datos lineales, lo que no estaría en él está en
  gris: **5 · Estirado** en Panorámica, **Alto rango dinámico**, **Tono** y **Espacio de color** en Apilado de
  estrellas. Posprocesado muestra en su lugar una línea naranja, porque su
  vista previa muestra el aspecto final.
- Para guardar la imagen tal como la ve, elija **Estirada (para ver)**.

**Perfil de color y datos de la cámara.** Los archivos TIFF, PNG y JPEG
llevan un perfil de color (ICC), así que editores y visores como darktable,
GIMP o Lightroom los muestran con los colores correctos. Una imagen conserva el
espacio de color de aquello de lo que se hizo: un apilado en Adobe RGB sigue en
Adobe RGB (véase 8), una foto de móvil en Display P3 sigue en Display P3. Las
fotos RAW y las fotos sin perfil dan sRGB, los datos lineales de fotos FITS o
XISF sRGB lineal (sRGB una vez estirados); una panorámica de fotos con perfiles
distintos es sRGB. Las imágenes también llevan los datos de la cámara (EXIF)
de la foto de referencia: cámara, objetivo, tiempo de exposición, diafragma,
ISO, distancia focal, fecha y hora; la panorámica queda marcada como derecha y
hecha con PanoStitch. El posprocesado conserva el espacio de color y los datos
de la cámara del archivo que abrió. Los apilados llevan solo el perfil. FITS y
XISF conservan sus propias palabras clave astronómicas.

Desmarque **Datos de la cámara (EXIF)** sobre el botón Guardar (Panorámica y
Posprocesado) para guardar sin ellos. La **posición GPS** que registró la
cámara o el teléfono solo se incluye si su propia casilla está marcada, para
que una imagen compartida no revele el lugar. Ambas elecciones se recuerdan.

---

## 14. Solución de problemas

| Problema | Qué probar |
|---|---|
| **No aparece ninguna ventana** | En Windows un mensaje dice por qué; en Linux y macOS inicie el programa desde una terminal y lea allí el error. La ventana necesita OpenGL 2.0 o más reciente: actualice el controlador gráfico (en PC antiguos, el del fabricante del chip gráfico). |
| **El programa se cerró inesperadamente** | En el siguiente inicio la línea de estado lo indica. Los detalles están en `crash.log` en la carpeta de ajustes (Linux `~/.config/panostitch`, Windows `%APPDATA%\panostitch`, macOS `~/Library/Application Support/panostitch`); adjúntelo al informar del problema. |
| **Controles cortados en el lateral** | Arrastre el borde entre un panel lateral y la imagen para ensancharlo. |
| **«Ocupado – espere…»** | Todavía se está ejecutando un paso; espere a que cambie la línea de estado. |
| **Una imagen se omite al cargar** | La línea de estado dice qué archivo y por qué. Para RAW, pruebe otro conversor en **RAW con**. Para FITS `.fz`, descomprima antes el archivo. |
| **La panorámica es casi negra** | Fotos: haga clic en **Exposición automática** o suba **Exposición (EV)** (las tomas nocturnas suelen necesitar de +1,5 a +4), o edite las fotos en RawTherapee (se usan entonces sus archivos `.pp3`). FITS y otros datos lineales: haga clic en **Estirado automático**. |
| **Las imágenes FITS se ven negras o blancas al cargar** | El estirado automático al cargar se basa en todas las imágenes FITS; una toma muy sobre- o subexpuesta puede desajustarlo. Quite esas tomas y haga clic en **Estirado automático** (o **Restablecer estirado** y ajústelo a mano). |
| **Las imágenes FITS se ven verdes** | Las tomas RAW de cámaras a color no tienen balance de blancos. Apílelas y calibre el color antes, o corrija el color del resultado en software de astronomía. |
| **Pocos puntos clave amarillos** | Baje el **Umbral de esquinas**; suba **Puntos clave máx.**; suba **Tamaño de detección (px)**. |
| **Puntos clave sobre todo en hierba, cielo o ruido** | Suba **Reducir ruido (σ px)** a 2–3. |
| **Imágenes marcadas `SIN ENLAZAR`** | Mírelas: ¿se solapan de verdad con otra imagen? Fotos a mano (móvil): elija el ajuste **a mano / móvil / interiores** y vuelva a **Emparejar**. Suba **Prueba de razón** (0,85–0,9) y **Distancia máx.** (0,4), baje **Inliers mín.**, suba **Reducir ruido (σ px)** y pulse **Emparejar** otra vez. Si sigue fallando, active **mostrar imágenes no enlazadas** y colóquelas con **Ctrl+arrastrar**. |
| **Un agujero en el cenit, o tomas solo de cielo sin enlazar (`SIN ENLAZAR`)** | Use los archivos RAW (se necesitan su distancia focal y su hora), mantenga **todos los pares** y pulse **Emparejar** de nuevo: las tomas solo de cielo se emparejan entonces por sus estrellas. Cada toma de cielo necesita unas decenas de estrellas y un buen solapamiento con sus vecinas. |
| **Filas hacia abajo (o el nadir) sin enlazar** | El suelo fotografiado de cerca se desplaza con el menor movimiento de la cámara (paralaje), y la hierba de noche es oscura y sobre todo ruido. Las fotos omitidas se prueban solas una vez más, con los detalles débiles de las zonas oscuras. Si aún queda alguna fuera: haga las filas del suelo con un cabezal panorámico que gire alrededor del objetivo, o tape el nadir después. |
| **Nubes, agua u otras cosas que se mueven** | Cambian entre tomas, así que no se pueden emparejar de forma fiable (las tomas con solo nubes suelen quedar sin enlazar). Haga esas partes rápido, una tras otra, o colóquelas a mano. |
| **Se usa un par erróneo** (líneas en todas direcciones, imágenes en el sitio equivocado) | Selecciónelo en el menú **Par** y haga clic en **Descartar par**. Con **refinar** activado, la mayoría de esos pares se descartan solos. |
| **Fantasmas (objetos duplicados)** | Mantenga **refinar** activado y use **Fusión → inteligente** (por defecto). Los problemas restantes vienen de cosas que cambiaron entre tomas (p. ej. una linterna encendida en una sola foto), o del **paralaje**: los objetos cercanos se desplazan contra el fondo cuando la cámara no gira alrededor de su objetivo (el «punto nodal»). |
| **Escalones de brillo visibles** | **◌ Viñeteo** (bandas en un cielo despejado) o **Igualar**, y luego afinar por imagen con **Brillo (sel.)**. Manchas de distinto color: **Igualar** (iguala también el color). |
| **Una costura donde una foto es más clara por un lado** | **◌ Viñeteo** con **Degradados por foto** activado: el cielo se aclaró mientras se fotografiaba (luces de una ciudad, amanecer, luna), o un destello. |
| **Horizonte curvado** | Ajuste **Cabeceo (°)** (y **Alabeo (°)** si está inclinado). |
| **Arriba o abajo muy estirado** | Use la proyección **esférica**; la línea de estado la sugiere cuando la panorámica llega muy arriba o abajo. |
| **Panorámica comprimida o estirada** | Ajuste **Focal (× auto)**. |
| **Panorámica enorme y deformada** | Un par erróneo (revise los pares), o use **esférica** / **cilíndrica** en vez de rectilínea. |
| **Lento o sin memoria** | Active **RAW a medio tamaño** antes de cargar; baje **Tamaño de vista previa (px)**. Las imágenes a resolución completa necesitan unos 12 bytes por píxel cada una, unos 300 MB para una imagen de 24 MP (75 MB a medio tamaño). Con muchas imágenes, el emparejado de *todos los pares* tarda más; *rejilla* es más rápido si conoce la disposición. Cuando guardar necesita más memoria de la libre, el mensaje dice qué **Tamaño de salida** cabe. |
| **El recorte automático deja solo una franja fina** | La panorámica está curvada. Enderécela antes con **Cabeceo (°)** y **Alabeo (°)** (y elija una proyección adecuada), luego **Recorte automático** otra vez. |
| **Un proyecto se abre sin algunas imágenes** | La línea de estado lista los archivos que faltan. Se movieron o renombraron, y no junto con el archivo de proyecto. Devuélvalos a su sitio, o añádalos de nuevo y empareje. |
| **Deshacer no hace nada** | Deshacer trabaja con cambios asentados; espere un momento tras el último cambio. Mientras se ejecuta un paso (*Ocupado*), deshacer espera. |
| **Todo va lento** | Active **RAW a medio tamaño** antes de cargar (RAW y FITS de cámaras a color); baje **Tamaño de vista previa (px)**. En la pestaña de apilado, **Medio tamaño** en Conversión RAW. |

---

## 15. Uso sin la ventana

`panocli` (`panocli.exe`) hace lo que hacen las pestañas, sin ventana: en un
servidor, por SSH, en un script o para una tanda de panoramas durante la
noche. Ejecuta el propio código de la ventana, así que los resultados son los
mismos, y nunca cambia los ajustes de la ventana. `panocli --help` lista las
órdenes y `panocli ORDEN --help` las opciones de una. El progreso sale en la
terminal (`--quiet`: nada); el código de salida es 0 cuando se escribió el
archivo y 1 con un mensaje de error en otro caso.

| Orden | Qué hace |
|---|---|
| `panocli pano IMÁGENES…` | Un panorama, como la pestaña Panorama (imágenes, una carpeta o un `.ppr`). |
| `panocli stack LIGHTS…` | Apilado de estrellas, como la pestaña Apilado de estrellas (también `panostack`). |
| `panocli combine APILADOS…` | Apilados mono de varios filtros combinados en color (Posprocesado, Combinar canales). |
| `panocli finish IMAGEN` | Posprocesado: un preajuste guardado, estirado, luz, color, tamaño. |
| `panocli timelapse FOTOGRAMAS…` | Un vídeo timelapse (MP4, WebM, GIF) o imágenes numeradas. |
| `panocli run PROYECTO` | Un proyecto guardado, hecho como en la ventana (`.ppr`, `.stackproj`, `.tlproj`). |

**Panoramas:**

```
panocli pano fotos/ -o pano.tif                           # todas las imágenes de una carpeta
panocli pano *.NEF --preset astro --projection spherical --auto-horizon \
        --vignetting --crop -o via_lactea.tif
panocli pano fotos/ --size 50 --save-project pano.ppr -o pequeno.jpg
panocli run pano.ppr -o pano.tif                     # un proyecto preparado en la ventana
```

`--preset` day, handheld, astro, deep-sky, macro o scan; `--projection` cualquiera de
las [Proyecciones](#6-proyecciones) (p. ej. `cylindrical`, `fisheye`,
`little_planet`); `--blend` smart, feather, seam o average; `--yaw`,
`--pitch`, `--roll` en grados; `--auto-horizon`; `--no-even-out` (dejar el brillo y el color de las fotos como se tomaron); `--vignetting` (con
degradados por foto, `--no-gradients` sin ellos), o `--corners EV` a mano;
`--crop` (recorte automático); `--fill` (rellenar zonas vacías);
`--size PORCENTAJE`; `--no-solve` (sin resolución astrométrica). `--pairs` muestra cada pareja de imágenes: puntos emparejados, inliers y si se aceptó o por qué no. Un proyecto
conserva sus emparejados y sus ajustes (una opción dada cambia solo el suyo); `--rematch` vuelve a emparejar. Los datos de la cámara (EXIF) de las fotos pasan al panorama: `--no-exif` los omite, `--gps` conserva también la posición GPS (`finish` admite las mismas dos opciones; las casillas de la ventana no cuentan aquí).

`--pre-ev EV`, `--pre-temperature X` (−100…100, o en kelvin: `5500K`) y `--pre-tint X` preeditan cada foto
antes de unirlas (véase [Preedición de fotos](#41-imágenes)); los grupos de un proyecto conservan la suya. `--ignore-orientation`: como **Ignorar la orientación EXIF** (un proyecto conserva su elección). `--pre-hot-pixels` quita los píxeles calientes, `--remove-trails` busca las estelas de satélites y aviones y las cubre; se avisa del tamaño de salida cuando amplía partes del panorama.

**Apilado de estrellas:**

```
panocli stack --preset milky-way --darks darks/ -o noche.tif lights/
panocli stack --mode trails --fade in --fill-gaps --auto-sky -o trazas.jpg lights/
panocli stack --preset narrowband --darks darks/ --flats flats/ -o m16.fits lights/
panocli stack --preview lights/                          # comprobación rápida, no se guarda nada
```

Todos los ajustes de la pestaña tienen su opción: los preajustes
(`milky-way`, `trails`, `deep-sky`, `narrowband`), las tomas de calibración,
la región de cielo (`--horizon`, `--auto-sky`, `--all-sky`), el rechazo, la
normalización, la extracción de fondo (`--bgx`, `--bg-model rbf`,
`--bg-strength`), la calibración de color, el estirado y, para filtros:
`--filter 1=Ha` (una rueda de filtros que solo escribe su posición),
`--palette SHO`, `--strength SII=2`, `--green`, `--magenta`,
`--cal OIII:flats=Ha` (la calibración de un filtro tomada de otro), `--plain`
(solo los apilados, sin imagen en color). `--ignore-orientation` apila los fotogramas tal como los registró el sensor. Las opciones dadas con `--preset` modifican el preajuste, en cualquier orden (`--preset milky-way --mode accumulation` acumula). Al final se imprimen el informe de
fotogramas y el registro del proceso. `panostack` es la misma orden
(`panostack OPCIONES LIGHTS…`).

**Combinar, posprocesar, timelapses:**

```
panocli combine m16_Ha.fits m16_OIII.fits m16_SII.fits --palette SHO --green 0.6 -o m16.fits
panocli combine rojo.fits=R verde.fits=G azul.fits=B --stretch auto -o rgb.tif
panocli finish pano.tif --preset "Mi look nocturno" --long-edge 2048 -o foro.jpg
panocli finish stack.fits --stretch auto --bgx --colorcal --saturation 1.2 --mix blue=0,20,-30 -o resultado.tif
panocli timelapse fotogramas/ --fps 25 --resolution 4k --deflicker strong --zoom 10 -o noche.mp4
```

El filtro de un apilado sale de su palabra clave FILTER o de su nombre, o se
indica tras `=`. `--preset` usa un preajuste guardado en la pestaña
Posprocesado; `--look ARCHIVO` lee un archivo de preajuste. El formato del
timelapse sigue al nombre de salida (`.mp4`, `.webm`, `.gif`, si no imágenes
numeradas); MP4 y WebM necesitan ffmpeg.

Más opciones de `finish`: `--texture`, `--clarity` y `--dehaze` (−1 … 1), `--temperature` (−100 … 100, o en kelvin como `3200K`) y `--tint` (−100 … 100), `--mix COLOR=TONO,SATURACIÓN,BRILLO` (el mezclador de color, −100 … 100 cada uno; `red`, `orange`, `yellow`, `green`, `aqua`, `blue`, `purple` o `magenta`; repítalo para más colores), `--sharpen` (0 … 5) con `--sharpen-radius`, `--bg-rbf` (el modelo RBF para `--bgx`), y `--fisheye` para el modo ojo de pez: sin valor, el círculo de imagen se busca en la imagen, o se da como `CX,CY,R` (fracciones del ancho); `--fisheye-black` pone el exterior en negro. Al apilar, `--bg-fisheye` mide el fondo solo dentro del círculo de imagen.

**Movimiento de cámara y extremos cortados de un timelapse:** `--zoom` y `--pan` van en porcentaje, como en la pestaña (`--zoom 10`; un valor de hasta 0.5 se lee como fracción, así que `0.1` también es 10 %). `--skip-first N` y `--skip-last N` omiten las primeras y las últimas N tomas.

**Limpiar un timelapse con sus fotogramas vecinos** (en la pestaña Timelapse: **Limpieza**, capítulo 10): `--hot-pixels` quita los píxeles calientes (puntos brillantes en el mismo sitio en cada fotograma); `--remove-trails` quita del cielo los trazos de aviones, satélites y meteoros; `--sky-frames N` promedia el cielo sobre N fotogramas alineados con las estrellas (3, 5, 7 o 9: menos parpadeo de estrellas y ruido del cielo), `--foreground-frames N` el primer plano sobre N fotogramas (menos ruido). `--sky-mask ARCHIVO` indica el cielo para ello (blanco = cielo, negro = primer plano, gris = mezcla; cualquier tamaño); sin ella, el cielo se encuentra solo.

**Menos memoria:** un servidor, un ordenador compartido o un contenedor
pueden dar al programa menos memoria de la que tiene la máquina. Los límites
de los contenedores (cgroups de Linux) se respetan solos;
`PANOSTITCH_MAX_MEMORY=6` limita el programa a 6 GB en cualquier sistema
(también en la ventana). Las imágenes se cargan entonces menos a la vez, y un
archivo demasiado grande para guardar indica qué tamaño de salida cabe.

**Unir desde su propio programa en Rust:** añada PanoStitch como dependencia
(`panostitch = { path = "…/PanoStitch" }` en su `Cargo.toml`) y luego:

```rust
use panostitch::io;
use panostitch::stitcher::{self, Projection, StitchParams};

fn main() -> Result<(), String> {
    let paths = vec!["a.NEF".to_string(), "b.NEF".into(), "c.NEF".into()];
    let p = StitchParams { projection: Projection::Spherical, ..Default::default() };
    let pano = stitcher::stitch_files(&paths, &p, true, &mut |m| println!("{m}"))?;
    io::save_panorama("pano.tif", &pano)
}
```

`examples/scripted.rs` es un ejemplo completo
(`cargo run --release --example scripted -- a.NEF b.NEF c.NEF`).
`stitch_files(paths, params, raw_half, log)` carga y une;
`stitch(images, params, log)` une imágenes que ya están en memoria.
Los campos de `StitchParams`, con sus valores por defecto:

| Campo | Por defecto | Significado |
|---|---|---|
| `layout` | Layout::All | qué pares emparejar: `All`, `Sequential`, `Grid` |
| `cols`, `snake` | 0 (todas las imágenes), `false` | disposición en rejilla |
| `refine` | `true` | refinado global |
| `feature_scale` | `0.5` | escala de detección |
| `nkeypoints` | `5000` |  |
| `denoise` | `1.5` |  |
| `ratio` | `0.8` |  |
| `max_distance` | `0.35` |  |
| `model` | `Model::Homography` | `Homography`, `Affine`, `Similarity`, `Translation` |
| `ransac_thresh` | `5.0` |  |
| `min_inliers` | `20` |  |
| `projection` | `Projection::Cylindrical` | cualquiera de las [Proyecciones](#6-proyecciones), p. ej. `Fisheye`, `LittlePlanet`, `Mollweide` |
| `blend` | `Blend::Smart` | `Smart`, `Feather`, `Seam`, `Average` |
| `sharpness` | `3.0` | modo difuminado: más alto = transiciones más estrechas |

**Mosaico FITS con un TIFF estirado y un resultado FITS lineal:**

```rust
use panostitch::stitcher::{Model, Projection, StitchParams};

let p = StitchParams { model: Model::Similarity, refine: false,
                       projection: Projection::Rectilinear, denoise: 0.75, ..Default::default() };
let mosaic = stitcher::stitch_files(&tiles, &p, false, &mut |_| {})?;
io::save_panorama("mosaic.fits", &mosaic)?;                          // lineal
let (black, mid, white) = stitcher::auto_stretch(&mosaic, 0.25, 2.8);
io::save_panorama("mosaic.tif", &stitcher::hist_stretch(&mosaic, black, mid, white))?;
```

Apilado de estrellas desde código: rellene un `stacker::StackConfig` (partiendo
de `StackConfig::default()`) y llame a
`stacker::stack(&config, false, &progress, None)`.

---

## 16. Archivos

| Archivo | Para qué sirve |
|---|---|
| `panostitch` (`panostitch.exe`, `PanoStitch.app`) | El programa (la ventana). |
| `panocli` (`panocli.exe`) | Todo desde la línea de comandos, sin ventana (`panocli --help`). |
| `panostack` (`panostack.exe`) | Apilado de estrellas desde la línea de comandos (`panostack --help`, lo mismo que `panocli stack`). |
| `*.ppr`, `*.stackproj`, `*.tlproj` | Sus archivos de proyecto (donde los guarde). |
| `ui.toml` en la carpeta de ajustes | Los interruptores de aspecto y el idioma (ver [Iniciar el programa](#12-iniciar-el-programa)). |
| `remembered/`, `recent_projects.txt`, `last_folder.txt` en la carpeta de ajustes | Los ajustes guardados para la siguiente sesión, los proyectos recientes, la carpeta en la que empiezan los diálogos. Bórrelos para empezar de cero. |
| `docs/manual_es.md` | Este manual (español). |
| `docs/manual_en.md`, `docs/manual_cs.md`, `docs/manual_de.md`, `docs/manual_fr.md`, `docs/manual_pl.md` | El manual en inglés, checo, alemán, francés y polaco. |

Código fuente (para compilar el programa usted mismo):

| Ruta | Contenido |
|---|---|
| `Cargo.toml` | El proyecto y las bibliotecas que usa. |
| `src/image.rs`, `src/io/` | Imágenes; carga y guardado (JPEG, PNG, TIFF, BMP, RAW, FITS, XISF). |
| `src/stitcher/` | Unión: puntos clave, emparejado, colocación, refinado, proyecciones, fusión. |
| `src/stacker/` | Apilado de estrellas. |
| `src/finish.rs` | Posprocesado: geometría, estirados (MTF, arcsinh, GHS), balance de blancos, luz, curvas, color, detalle. |
| `src/gui/` | La ventana: las cuatro pestañas, los diálogos de archivos, el manual integrado y los textos de la ventana en seis idiomas (`i18n_*.rs`). |
| `src/cli.rs` | La línea de comandos (`panocli`). |
| `src/bin/` | Los programas: `panostitch` (la ventana), `panocli` y `panostack`. |
| `tests/` | Pruebas: apilado sobre escenas nocturnas sintéticas, unión, posprocesado, formatos de archivo, las pestañas de la ventana (también pulsadas como lo haría un usuario) y la línea de comandos. Ejecútelas con `cargo test --release`. |
| `examples/scripted.rs` | Usar la unión desde su propio código Rust. |

---

## 17. Preguntas frecuentes

**¿Es gratis? ¿Envía mis fotos a algún sitio?**
Es gratis y de código abierto (GNU GPL 3 o posterior): sin cuenta, sin anuncios, sin suscripción. Nunca se conecta a Internet; sus fotos se quedan en su ordenador.

**Windows o macOS avisa al iniciarlo.**
Las descargas aún no están firmadas (los certificados de firma cuestan dinero). El aviso se refiere a la firma que falta, no a algo encontrado en el programa. Cómo iniciarlo de todos modos: [Iniciar el programa](#12-iniciar-el-programa).

**¿Dónde está la pestaña Apilado de estrellas (o la astrometría, FITS)?**
En el modo **☀ Día** las herramientas para el cielo nocturno están ocultas. Haga clic en **★ Noche** arriba a la derecha. Ocultar no cambia ningún ajuste.

**Mi resultado sale negro, gris o apagado.**
Las fotos nocturnas y las tomas astronómicas son *lineales*: la luz tal como se midió, que se ve oscura hasta que se estira. Haga clic en **Estirado automático** (en la pestaña Panorama también **Exposición automática**). Un archivo guardado como **Lineal (para procesar)** (FITS, XISF, TIFF) se ve oscuro en los visores normales; es normal, está pensado para seguir procesándolo. Para una imagen que mirar, guarde **Estirada (para ver)**, o JPEG / PNG. **Vista** → **Como se guarda** muestra lo que contendrá el archivo; vea [Guardar](#13-guardar).

**Algunas fotos se quedan `SIN ENLAZAR`.**
Compruebe que cada una se solapa de verdad con una vecina (un tercio o más). Fotos a mano o con el móvil: elija el preajuste **a mano / móvil / interiores** y otra vez **Emparejar**. Las tomas solo de cielo necesitan los archivos RAW y **todos los pares**: así se emparejan por sus estrellas. El suelo cercano a la cámara se desplaza entre tomas (paralaje) y puede no emparejarse en absoluto. Más en [Solución de problemas](#14-solución-de-problemas); como último recurso, active **mostrar imágenes no enlazadas** y colóquelas con **Ctrl+arrastrar**.

**Mi apilado muestra pequeños trazos o puntos de color.**
Los píxeles calientes del sensor: al alinear las tomas por las estrellas, cada uno se estira en un trazo corto rojo, verde o azul. Lo mejor: tomar darks (misma exposición, ISO y temperatura, con la tapa puesta) y añadirlos. Sin darks, **Quitar los píxeles calientes** (Apilado de estrellas, bajo las tomas de luz) los quita.

**Va lento o se queda sin memoria.**
Active **RAW a medio tamaño** antes de cargar (Panorama: **Avanzado** en la columna izquierda; Apilado de estrellas: **Medio tamaño**): 4× más rápido, una cuarta parte de la memoria. En la pestaña Panorama los RAW se vuelven a leer a tamaño completo para guardar. Cuando guardar necesita más memoria de la libre, el mensaje dice qué **Tamaño de salida** cabe.

**Los RAW de mi cámara no se leen, o salen girados.**
Pruebe otro conversor en **RAW con**; para una cámara que el decodificador integrado no conoce, instale LibRaw y elija **libraw**. Fotos giradas mal (tomadas hacia arriba, etiquetas de orientación mezcladas): **Ignorar la orientación EXIF**. Vea [Archivos RAW](#11-archivos-raw).

**¿En qué formato guardo?**
Para compartir o imprimir: JPEG (pequeño) o TIFF de 16 bits (la mejor calidad). Para seguir procesando en la pestaña Posprocesado, Siril o PixInsight: FITS o XISF, **Lineal (para procesar)**. Vea [Guardar](#13-guardar).

**¿Se puede usar sin la ventana?**
Sí: `panocli` hace desde un terminal lo que hacen las pestañas (`panocli --help`), y `panocli run` vuelve a ejecutar un proyecto guardado en la ventana, por ejemplo con otras fotos. Vea [Uso sin la ventana](#15-uso-sin-la-ventana).

**¿Algo no funciona, o tiene una idea?**
Avise en la [página de incidencias (issues)](https://github.com/AstroGibbon363/panostitch/issues): qué hizo, qué pasó, la versión de PanoStitch y su sistema. Las capturas de pantalla ayudan; si el programa se cerró, adjunte `crash.log` (vea [Solución de problemas](#14-solución-de-problemas)). Hace falta una cuenta gratuita de GitHub.

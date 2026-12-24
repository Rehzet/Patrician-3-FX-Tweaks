# Patrician III 1.13 (FX): cómo se amplió el menú de resoluciones

Documentación técnica completa de la modificación de `Patrician3.exe`: pasar de las 3 resoluciones fijas del menú de Opciones a una lista de hasta 16.

- **Ejecutable original:** `Patrician3.exe` 1.13, FX Interactive, español. 2 965 504 bytes. SHA-256 `124ea87f04fe6067e4af3767ed88957d14002994590253a8e093fdf1bb4b8b40`.
- **Resultado probado:** 9 resoluciones en el menú. Partidas a 1600x900, 1920x1080, 2560x1440 y 1280x720 (también cambiando dentro de la partida) en Wine. Capturas en `pruebas/`.
- **Archivos relacionados:**

  | Archivo | Qué contiene |
  |---|---|
  | `asm/cave.S` | fuente del código nuevo |
  | `asm/cave.lst` | listado ensamblado con direcciones |
  | `asm/sites.py` | ensamblado de los 5 bloques reescritos |
  | `asm/prototipo_parche.py` | primer parcheador en Python, el que se probó en el juego |
  | `src/patcher.rs` | el parcheador de la herramienta (Rust); produce el mismo resultado byte a byte |
  | `asm/cave.hex`, `asm/menu.hex` | los bytes ensamblados de `cave.S` y `menu.S` que escribe la herramienta |
  | `MECHANICS.md` | resumen de reglas y valores |

---

## Índice

1. [Convenciones](#1-convenciones)
2. [Herramientas y método](#2-herramientas-y-método)
3. [Cómo funciona el menú original](#3-cómo-funciona-el-menú-original)
4. [Por qué un cambio simple no basta](#4-por-qué-un-cambio-simple-no-basta)
5. [La pieza clave: el tamaño del marco está en memoria](#5-la-pieza-clave-el-tamaño-del-marco-está-en-memoria)
6. [Diseño de la solución](#6-diseño-de-la-solución)
7. [Dónde cabe el código nuevo: la cola de `.rsrc`](#7-dónde-cabe-el-código-nuevo-la-cola-de-rsrc)
8. [Mapa de memoria del área nueva](#8-mapa-de-memoria-del-área-nueva)
9. [El código nuevo, función por función](#9-el-código-nuevo-función-por-función)
10. [Desvíos (hooks) en las funciones originales](#10-desvíos-hooks-en-las-funciones-originales)
11. [Los 5 sitios casilla → tamaño](#11-los-5-sitios-casilla--tamaño)
12. [Forzar el diseño grande para cualquier ancho](#12-forzar-el-diseño-grande-para-cualquier-ancho)
13. [Textos del menú](#13-textos-del-menú)
14. [Cabecera PE](#14-cabecera-pe)
15. [Archivos de datos: .ini y .bmp](#15-archivos-de-datos-ini-y-bmp)
16. [Registro de Windows y P2.CFG](#16-registro-de-windows-y-p2cfg)
17. [Lista completa de bytes cambiados](#17-lista-completa-de-bytes-cambiados)
18. [Cómo se probó](#18-cómo-se-probó)
19. [Cómo reproducirlo a mano](#19-cómo-reproducirlo-a-mano)
20. [Cómo deshacerlo](#20-cómo-deshacerlo)
21. [Límites conocidos y siguientes pasos](#21-límites-conocidos-y-siguientes-pasos)
22. [Historia: del método del repositorio al menú ampliado](#22-historia-del-método-del-repositorio-al-menú-ampliado)
23. [Mapa a pantalla completa: una sección y una textura por resolución](#23-mapa-a-pantalla-completa-una-sección-y-una-textura-por-resolución)
24. [Ultrapanorámico: mapa centrado con marco y carta de navegación sin repetición](#24-ultrapanorámico-mapa-centrado-con-marco-y-carta-de-navegación-sin-repetición)
25. [Tecla M para abrir y cerrar el mapa](#25-tecla-m-para-abrir-y-cerrar-el-mapa)
26. [Herramienta para cualquier persona](#26-herramienta-para-cualquier-persona-carpeta-del-juego-copia-de-seguridad-obligatoria-y-restauración)
27. [Menú principal a la resolución elegida](#27-menú-principal-a-la-resolución-elegida)
28. [La herramienta, sin Godot (Rust)](#28-la-herramienta-sin-godot-rust)
29. [Saltar los vídeos de inicio](#29-saltar-los-vídeos-de-inicio)
30. [Resoluciones que admite la pantalla](#30-resoluciones-que-admite-la-pantalla)
31. [Atajos de teclado personalizables](#31-atajos-de-teclado-personalizables)
32. [Ventana sin bordes](#32-ventana-sin-bordes)
33. [Fotogramas por segundo en las Opciones del juego](#33-fotogramas-por-segundo-en-las-opciones-del-juego)

---

## 1. Convenciones

- **VA:** dirección virtual en memoria (ImageBase `0x400000`). **Archivo:** posición en el fichero.
- Conversión de direcciones a posición en el fichero:

  | Sección | VA | Archivo | Fórmula |
  |---|---|---|---|
  | `.text` | 0x401000–0x66AB45 | 0x1000 | archivo = VA − 0x400000 |
  | `.rdata` | 0x66B000 | 0x26B000 | archivo = VA − 0x400000 |
  | `.data` | 0x693000 | 0x293000 | archivo = VA − 0x400000 (solo hasta 0x6CD000; el resto no tiene bytes en el fichero) |
  | `.rsrc` | 0x716000 | 0x2CD000 | archivo = VA − 0x716000 + 0x2CD000 = VA − 0x449000 |

- Ensamblador x86 de 32 bits, sintaxis Intel. Números en hexadecimal con `0x`.
- El código del juego es C++ de Visual C++ 6: `thiscall` (objeto en `ECX`, argumentos en la pila; quien es llamado limpia la pila con `ret N`).
- Los nombres `FUN_xxxxxxxx` son los que da Ghidra a cada función.

## 2. Herramientas y método

1. **Análisis estático:**
   - Craft Anything con Ghidra 12.1.4, para el pseudo-C de cada función citada.
   - `objdump -d -M intel`, para el desensamblado exacto y los bytes.
   - Búsqueda de patrones de bytes y de cadenas.
2. **Punto de partida:** el repositorio `Rehzet/Patrician3FX-Resoluciones`, cuyo `p3_hex_replace.py` sustituye las constantes de 1024x768 y 1280. Ver el apartado 22.
3. **Ensamblado:** `as --32` + `ld -m elf_i386 -Ttext=<VA> --oformat binary`. Así se genera código binario puro, montado en su dirección final.
4. **Pruebas dinámicas:**
   - Una copia de la instalación del juego (Wine, prefijo `~/Games/patrician3/prefix`) en una pantalla X virtual (`Xvfb :99`, 2560x1600).
   - El juego dentro de un escritorio virtual de Wine (`wine explorer /desktop=p3test,2560x1600 Patrician3.exe`), porque Xvfb no permite cambiar de modo de vídeo y sin esto el juego falla con «SetDisplayMode failed».
   - Pulsaciones y clics mediante un programa mínimo en C con XTest, y capturas con `import -display :99 -window root`.

## 3. Cómo funciona el menú original

### 3.1 Pantalla de Opciones — `FUN_004854d0` (dibujo)
- Dibuja la fila «Resolución de pantalla» con el texto `PTR_s_800_x_600[obj+0x168]`. Es la tabla de punteros de VA 0x6A0278, leída por la instrucción de 0x485A79: `mov edx,[ecx*4+0x6a0278]`.
- Textos originales en `.data`:

  | VA | Archivo | Texto | Hueco |
  |---|---|---|---|
  | 0x6A01B8 | 0x2A01B8 | `800 x 600` | 12 bytes |
  | 0x6A01C4 | 0x2A01C4 | `1024 x 768` | 12 bytes |
  | 0x6A01D0 | 0x2A01D0 | `1280 x 1024` | 12 bytes |

- La tabla de 3 punteros (0x6A0278..0x6A0283) va seguida de otro puntero (0x6A0284) que también usa el menú. Por eso no se puede alargar en su sitio.
- En el objeto de la pantalla de Opciones, `+0x168` es el índice de resolución y `+0x164` el de profundidad de color (0 = 16 bits, 1 = 32 bits).

### 3.2 El «objeto de modos» (en `obj+0x1CC`)
Lo crea y prepara `FUN_00429490` desde 0x484A46.

| Campo | Contenido |
|---|---|
| `+0x04` | índice de resolución (0..2) |
| `+0x08` | índice de profundidad (0..1) |
| `+0x0C`, `+0x10` | botones − y + de resolución (objetos `obj+0x2A8` y `obj+0x390`) |
| `+0x14`, `+0x18` | botones − y + de profundidad (`obj+0x478` y `obj+0x560`) |
| `+0x1C..+0x30` | tabla de disponibilidad 3×2: `[profundidad*3 + resolución]`, valores 0 = UNTESTED, 1 = OK, 2 = INAVAILABLE |

Funciones de este objeto (todas limitan la resolución a 0..2):

| Función | Qué hace |
|---|---|
| `FUN_00429540(i)` | Elige la resolución `i`. Acota a 0..2; solo la acepta si su estado es 1 (OK), y si no, busca otra que lo sea. Luego llama a `FUN_00429760`. |
| `FUN_00429880()` / `FUN_004298d0()` | Botones + y −: prueban `i+1`, `i+2` / `i−1`, `i−2` dentro de 0..2. |
| `FUN_004295f0(d)` | Elige la profundidad; mira la disponibilidad de `[d*3 + i]`. |
| `FUN_004296d0(i)` | ¿Está disponible la resolución `i`? |
| `FUN_00429760()` | Calcula 4 booleanos y llama a `vfunc 0x34` de cada botón para encenderlo o apagarlo. |
| `FUN_004299c0` | Lee el registro, ver el apartado 16. |

### 3.3 De la casilla a la resolución (5 sitios)
En cinco lugares el índice se convierte en ancho y alto con una cadena de `if`:
```
idx==0 → mov [esp+X],0x320 ; mov [esp+Y],0x258   (800x600)
idx==1 → mov [esp+X],0x400 ; mov [esp+Y],0x300   (1024x768)
idx==2 → mov [esp+X],0x500 ; mov [esp+Y],0x400   (1280x1024)
```

| Bloque (VA) | Función | Origen del índice | Destino |
|---|---|---|---|
| 0x44A76D–0x44A7B0 | dentro del bucle principal | byte `[cfg+0x1F]` (configuración guardada, `cfg = [0x6F3AD0]`) | `[esp+0x4C]`/`[esp+0x50]` |
| 0x453D56–0x453D98 | `FUN_00453a70` (empezar o cargar partida) | `ESI = [opciones+0x168]` | `[esp+0x18]`/`[esp+0x1C]` |
| 0x45997B–0x4599B8 | — | byte `[cfg+0x1F]` | `[esp+0x3C]`/`[esp+0x40]` |
| 0x4869E7–0x486A28 | al pulsar OK en Opciones | `EAX = [ebp+0x168]` | `[esp+0x48]`/`[esp+0x4C]` |
| 0x48A9FB–0x48AA3D | — | `EAX = [esi+0x168]` | `[esp+0x24]`/`[esp+0x28]` |

Después se llama a `FUN_004117a0(hwnd, modo)`, que cambia el modo y guarda **el ancho en `0x6E27D0` y el alto en `0x6E27D4`**. Si falla, 0x486A02 pone la casilla a 0: el juego vuelve a 800x600.

`FUN_00453a70` pone primero 800x600x16 y, si el indicador `+0x2639` está activo, aplica la casilla del menú. Por eso la resolución elegida en el menú principal se aplica al empezar o cargar partida, como observó la persona; dentro de la partida se aplica al pulsar OK.

### 3.4 El diseño de pantalla depende del ancho exacto

| Función | Qué hace con el ancho |
|---|---|
| `FUN_00450620` (0x4506A0…) | `if (ancho == 800)` → diseño 800 (objeto `+0x8E0`, sección 0 de accelMap). `else if (ancho == 0x400)` → diseño 1024 (`+0x9B8` barra, `+0xD18` panel, sección 1). `else if (ancho == 0x500)` → diseño 1280 (`+0xA90` barra, `+0xDF0` panel, sección 2). `else` → **se salta todo el diseño**. Luego coloca la columna derecha en `x = ancho de la barra` (vfunc 0x44). |
| `FUN_00450bc0` (0x450BC0…) | El mismo `if` triple para elegir la barra (reparte los botones en ancho/6). En 0x450DD0, margen = 0 si 800; si no, `((ancho − 0x400) ≠ 0 ? −16 : 0) + 30`, es decir, 30 px en el diseño 1024 y 14 px en el 1280. |
| `FUN_00428260` (0x428381) | `if (ancho == 0x500)` → gráfico 0x7545 (variante 3); si no, 0x7555 (variante 1). |

### 3.5 Piezas del marco — `FUN_0044b910` + `screenGame.ini`
Asocia nombres a animaciones:

| Nombre | Animación | Diseño |
|---|---|---|
| `ObenLinks800Anim` | ANIM1 | 800 |
| `ObenLinks1024Anim` | ANIM41 | 1024 |
| `ObenLinks1280Anim` | ANIM42 | 1280 |
| `RechtsUnten1024Anim` | ANIM43 | 1024 |
| `RechtsUnten1280Anim` | ANIM44 | 1280 |

Todas son objetos de interfaz con vtable `0x66B658` (constructor `0x401060`).

## 4. Por qué un cambio simple no basta

- **El método del repositorio** cambia constantes: solo puede sustituir una de las 3 casillas.
- **Se pueden poner dos resoluciones nuevas** aprovechando los dos diseños grandes (1024 y 1280), como hizo la versión anterior de este mod.
- **Para más de tres casillas** hay cuatro obstáculos:
  1. Todas las funciones del objeto de modos acotan a 0..2 y miran una tabla de disponibilidad de 6 entradas, seguida de otros datos.
  2. La tabla de textos no se puede alargar en su sitio.
  3. Los 5 sitios casilla → tamaño son cadenas de `if` fijas.
  4. **El marco:** el juego solo tiene 3 juegos de piezas y elige por ancho exacto. Si el tamaño de esas piezas fuera fijo, cada resolución necesitaría su propio `.ini`.

El obstáculo 4 era el decisivo. El apartado 5 explica por qué no lo es.

## 5. La pieza clave: el tamaño del marco está en memoria

El pseudo-C de `GetSize` (`FUN_00402340`, vfunc 0x40 de la vtable 0x66B658) muestra que el tamaño se calcula a partir de los rectángulos del fotograma actual:
```c
rects = *(int**)(obj + 0xA0);            // tabla de punteros, uno por fotograma
r     = rects[frame];                     // frame = 0 para piezas de un fotograma (+0x94 < 2)
for (k = 0; k < count[frame]; k++) {      // count = *(int**)(obj+0xA4)
    w = max(w, r[k].x + r[k].ancho);      // rect de 16 bytes: {x, y, ancho, alto}
    h = max(h, r[k].y + r[k].alto);
}
```
- `vfunc 0x44` (0x401F70) devuelve el ancho y `vfunc 0x48` (0x401F90) el alto, ambos a partir de `GetSize`.
- **El rectángulo `{x, y, ancho, alto}` está en memoria escribible**, así que cambiar `rect[0].ancho` (offset `+8`) y `rect[0].alto` (offset `+0xC`) cambia el tamaño de la pieza para todo el juego: también para la columna derecha, que se coloca en `ancho de la barra`.
- La **posición** se escribe con `vfunc 0x78` (0x402110). Recibe `(x, y)` y guarda `{x, y, 0}` en `+0x20` a través de `vfunc 0x7C` (0x4020F0); `vfunc 0x84` la lee.
- **Error en la primera prueba:** se usó `vfunc 0x64` (0x402070, que escribe `+0x14/+0x18`) y el panel quedaba negro. Con `vfunc 0x78` se dibuja bien.

**Consecuencia:** basta con usar siempre el diseño 1280, con texturas tan grandes como la mayor resolución, y recortar la barra y el panel al tamaño real cada vez que se aplica un modo.

## 6. Diseño de la solución

| # | Problema | Solución |
|---|---|---|
| 1 | Índice acotado a 0..2 y disponibilidad del registro | Sustituir las 6 funciones del objeto de modos por versiones nuevas que acotan a `0..N−1` y no miran el registro para resoluciones |
| 2 | Textos | Tabla nueva de punteros y textos; cambiar la dirección en 0x485A7C |
| 3 | Casilla → tamaño | Reescribir los 5 bloques en su sitio para que lean `tabla[i] = {ancho, alto}` |
| 4 | Diseño por ancho exacto | Cualquier ancho distinto de 800 entra en la rama 1280 |
| 5 | Tamaño del marco | Desvío al inicio de la rama 1280 de `FUN_00450620`: barra.ancho = ancho − 284, panel.alto = alto − 600, panel en (ancho − 284, 600) |
| 6 | Espacio para código y tablas | Cola de ceros de `.rsrc`, marcada como ejecutable |
| 7 | Imágenes e .ini | Preparar el diseño 1280 para la resolución mayor de la lista |

La casilla 0 sigue siendo 800x600 con su diseño propio.

## 7. Dónde cabe el código nuevo: la cola de `.rsrc`

Secciones del PE original:

| Sección | VA | VirtualSize | Archivo | Tamaño en archivo | Atributos |
|---|---|---|---|---|---|
| .text | 0x401000 | 0x269B45 | 0x1000 | 0x26A000 | 0x60000020 |
| .rdata | 0x66B000 | 0x274B6 | 0x26B000 | 0x28000 | 0x40000040 |
| .data | 0x693000 | 0x8235C | 0x293000 | 0x3A000 | 0xC0000040 |
| .rsrc | 0x716000 | **0x6840** | 0x2CD000 | **0x7000** | 0x40000040 |

- `.rsrc` ocupa 0x7000 bytes en el fichero pero solo usa 0x6840. Los 0x7C0 bytes restantes (**archivo 0x2D3840–0x2D4000, VA 0x71C840–0x71D000**) son ceros.
- Esos bytes ya se cargan en memoria, porque SizeOfImage es 0x31D000 y llega hasta 0x71D000.
- Basta con declarar `VirtualSize = 0x7000` y añadir permiso de ejecución. No hace falta crear una sección nueva ni cambiar SizeOfImage.
- El directorio de recursos no apunta a esa zona, así que el icono, el manifiesto y los demás recursos no se ven afectados.
- `DllCharacteristics = 0` (sin NX-compat), pero se marca igualmente como ejecutable por seguridad.

## 8. Mapa de memoria del área nueva

| VA | Archivo | Tamaño | Contenido |
|---|---|---|---|
| 0x71C880 | 0x2D3880 | 376 B (0x178) | Código (`asm/cave.S`) |
| 0x71CBFC | 0x2D3BFC | 4 B | `N`: número de resoluciones (2..16) |
| 0x71CC00 | 0x2D3C00 | 16 × 8 B | Tabla `{ancho:u32, alto:u32}` |
| 0x71CC80 | 0x2D3C80 | 16 × 4 B | Punteros a los textos |
| 0x71CCC0 | 0x2D3CC0 | 16 × 12 B | Textos `"1920 x 1080\0"` (máx. 11 caracteres; si no caben, `"3840x2160"`) |
| 0x71CD80 | 0x2D3D80 | 11 × 4 B | Punteros a los textos de los fotogramas por segundo (apartado 33) |
| 0x71CDB0 | 0x2D3DB0 | 11 × 12 B | Textos de los fotogramas por segundo (`"50"` … `"Sin límite"`, `"30"`) |
| 0x71CE40 | 0x2D3E40 | 11 × 1 B | Fotograma más corto en ms para cada índice |

Puntos de entrada del código:

| Rutina | VA | Sustituye a |
|---|---|---|
| select | 0x71C880 | FUN_00429540 |
| next | 0x71C8A7 | FUN_00429880 |
| prev | 0x71C8B2 | FUN_004298d0 |
| available | 0x71C8BD | FUN_004296d0 |
| setdepth | 0x71C8D7 | FUN_004295f0 |
| arrows | 0x71C8FB | FUN_00429760 |
| resize | 0x71C953 | (desvío desde 0x4506C6) |
| mapsec | 0x71C9BC | (desvío desde 0x450757; ver el apartado 23) |

Ejemplo de la lista por defecto (N = 9):

| i | ancho × alto | bytes de la tabla |
|---|---|---|
| 0 | 800 × 600 | `20 03 00 00 58 02 00 00` |
| 1 | 1024 × 768 | `00 04 00 00 00 03 00 00` |
| 2 | 1280 × 720 | `00 05 00 00 d0 02 00 00` |
| 3 | 1366 × 768 | `56 05 00 00 00 03 00 00` |
| 4 | 1600 × 900 | `40 06 00 00 84 03 00 00` |
| 5 | 1920 × 1080 | `80 07 00 00 38 04 00 00` |
| 6 | 1920 × 1200 | `80 07 00 00 b0 04 00 00` |
| 7 | 2560 × 1080 | `00 0a 00 00 38 04 00 00` |
| 8 | 2560 × 1440 | `00 0a 00 00 a0 05 00 00` |

## 9. El código nuevo, función por función

El listado completo con bytes está en `asm/cave.lst`. Lo que hace cada rutina:

### 9.1 `select(i)` — 0x71C880 (thiscall, `ret 4`)
```asm
mov  eax,[esp+4]        ; i
test eax,eax / jge / xor eax,eax      ; si i<0 → 0
mov  edx,[0x71CBFC]     ; N
cmp  eax,edx / jl / lea eax,[edx-1]   ; si i>=N → N-1
mov  [ecx+4],eax        ; objeto_de_modos.indice = i
push ecx / call arrows / pop ecx      ; actualizar botones
mov  eax,[ecx+4]
ret  4
```
A diferencia del original, no consulta la tabla de disponibilidad (`+0x1C`), que solo tiene sitio para 3 resoluciones. Así no se lee memoria ajena para índices ≥ 3.

### 9.2 `next()` — 0x71C8A7 y `prev()` — 0x71C8B2
`select(indice ± 1)`. Al acotar, en los extremos no cambia nada.

### 9.3 `available(i)` — 0x71C8BD (`ret 4`)
Devuelve `AL = 1` si `0 ≤ i < N`; si no, 0.

### 9.4 `setdepth(d)` — 0x71C8D7 (`ret 4`)
Acota `d` a 0..1, lo guarda en `+8`, llama a `arrows` y devuelve `+8`. El original miraba `tabla[d*3 + i]`, que se sale de la tabla para `i ≥ 3`.

### 9.5 `arrows()` — 0x71C8FB
Construye 4 bits en `EBX`:

| Bit | Botón | Se enciende si… |
|---|---|---|
| 0 | resolución − | índice > 0 |
| 1 | resolución + | índice < N−1 |
| 2 | profundidad − | profundidad > 0 |
| 3 | profundidad + | profundidad < 1 |

Para cada botón `k` (`[esi+0xC+k*4]`), si existe llama a `boton->vfunc 0x34((EBX >> k) & 1)`. Conserva `EBX`, `ESI` y `EDI`. Probado: el «−» se apaga en 800x600 y el «+» en la última resolución.

### 9.6 `resize` — 0x71C953 (se llega con `jmp` desde 0x4506C6; `ESI` = pantalla de juego)
```asm
pusha
mov  edi,[0x6E27D0] ; sub edi,284      ; ancho de la barra = ancho − 284
mov  ebx,[0x6E27D4] ; sub ebx,600      ; alto del panel  = alto − 600
lea  ecx,[esi+0xA90]                   ; barra superior (ObenLinks1280Anim)
mov  eax,[ecx+0xA0] ; test ; jz        ; tabla de fotogramas
mov  eax,[eax]      ; test ; jz        ; rects del fotograma 0
mov  [eax+8],edi                       ; rect[0].ancho
lea  ecx,[esi+0xDF0]                   ; panel inferior derecho (RechtsUnten1280Anim)
… igual …
mov  [eax+0xC],ebx                     ; rect[0].alto
lea  ecx,[esi+0xDF0]
push 600 ; push edi                    ; (x = ancho − 284, y = 600)
mov  eax,[ecx] ; call [eax+0x78]       ; SetPos
popa
mov  eax,[esi+0xA90]                   ; instrucción original sustituida (6 bytes)
push 0x4506CC ; ret                    ; volver justo detrás del desvío
```
`FUN_00450620` se ejecuta en cada cambio de modo, así que el marco se ajusta al empezar o cargar partida y al cambiar de resolución dentro de ella (probado).

## 10. Desvíos (hooks) en las funciones originales

Los primeros 5 bytes de cada función original se sustituyen por `jmp rel32` (`E9` + desplazamiento = destino − (origen + 5)). El resto de cada función queda sin uso.

| VA | Archivo | Original (5 bytes) | Nuevo | Destino |
|---|---|---|---|---|
| 0x429540 | 0x29540 | `8b 44 24 04 53` | `e9 3b 33 2f 00` | select 0x71C880 |
| 0x429880 | 0x29880 | `8b 41 04 56 be` | `e9 22 30 2f 00` | next 0x71C8A7 |
| 0x4298D0 | 0x298D0 | `8b 41 04 56 be` | `e9 dd 2f 2f 00` | prev 0x71C8B2 |
| 0x4296D0 | 0x296D0 | `8b 44 24 04 85` | `e9 e8 31 2f 00` | available 0x71C8BD |
| 0x4295F0 | 0x295F0 | `8b 44 24 04 53` | `e9 e2 32 2f 00` | setdepth 0x71C8D7 |
| 0x429760 | 0x29760 | `83 ec 18 8b 41` | `e9 96 31 2f 00` | arrows 0x71C8FB |
| 0x4506C6 | 0x506C6 | `8b 86 90 0a 00 00` | `e9 88 c2 2c 00 90` | resize 0x71C953 |
| 0x450757 | 0x50757 | `6a 02 51 8b cc` | `e9 60 c2 2c 00` | mapsec 0x71C9BC (apartado 23) |

Se mantienen las convenciones originales: `select`, `available` y `setdepth` limpian 4 bytes (`ret 4`); `next`, `prev` y `arrows`, ninguno.

## 11. Los 5 sitios casilla → tamaño

Cada cadena de `if` se reescribe **en su sitio y con la misma longitud** (el sobrante se rellena con `NOP`). No se toca ningún registro que el código siguiente necesite: se usa el propio registro del índice con direccionamiento `[reg*8+tabla]`, y `push`/`pop` de memoria a memoria. `pop [esp+X]` calcula la dirección después de sumar 4 a `ESP`, así que `X` es el mismo desplazamiento que usaba el original.

Ejemplo del sitio 0x4869E7 (índice en `EAX`):
```asm
cmp  eax,[0x71CBFC]          ; 3b 05 fc cb 71 00
jae  fin                     ; 73 16   (índice fuera de rango: no tocar)
push dword [eax*8+0x71CC00]  ; ff 34 c5 00 cc 71 00
pop  dword [esp+0x48]        ; 8f 44 24 48            ← ancho
push dword [eax*8+0x71CC04]  ; ff 34 c5 04 cc 71 00
pop  dword [esp+0x4C]        ; 8f 44 24 4c            ← alto
fin: nop × 35
```

| Sitio | Longitud | Índice | Destinos | Nota |
|---|---|---|---|---|
| 0x44A76D | 67 | `movzx eax,byte [ecx+0x1F]` | `[esp+0x4C]`/`[esp+0x50]` | `ECX` (config) se conserva |
| 0x453D56 | 66 | `ESI` | `[esp+0x18]`/`[esp+0x1C]` | |
| 0x45997B | 61 | `movzx eax,byte [ecx+0x1F]` | `[esp+0x3C]`/`[esp+0x40]` | |
| 0x4869E7 | 65 | `EAX` | `[esp+0x48]`/`[esp+0x4C]` | |
| 0x48A9FB | 66 | `EAX` | `[esp+0x24]`/`[esp+0x28]` | |

Los bytes exactos están en `src/patcher.rs` (constante `SITES`) y en el apartado 17. La configuración guarda el índice en un byte (`[cfg+0x1F]`) y en P2.CFG como número (`AUFLOESUNG=%d`), así que cabe sin problema hasta 16.

## 12. Forzar el diseño grande para cualquier ancho

| VA | Archivo | Original | Nuevo | Efecto |
|---|---|---|---|---|
| 0x4506B0 | 0x506B0 | `3d 00 04 00 00` (`cmp eax,0x400`) | `3d ff ff ff ff` | la rama 1024 de FUN_00450620 nunca se toma |
| 0x4506C0 | 0x506C0 | `0f 85 ff 01 00 00` (`jne` saltar diseño) | 6 × `90` | cualquier ancho ≠ 800 entra en la rama 1280 |
| 0x450BD5 | 0x50BD5 | `3d 00 04 00 00` | `3d ff ff ff ff` | igual en FUN_00450bc0 |
| 0x450BE1 | 0x50BE1 | `75 45` | `90 90` | igual en FUN_00450bc0 |
| 0x450DDB | 0x50DDB | `2d 00 04 00 00` (`sub eax,0x400`) | `2d ff ff ff ff` | margen de los botones = 14 px (el del diseño 1280) |
| 0x42838B | 0x2838B | `74 11` (`je`) | `eb 11` (`jmp`) | FUN_00428260 usa siempre el gráfico 0x7545 del diseño 1280 |

El `cmp eax,0x500` de 0x4506BB y 0x450BDC se queda como está: ya no hay salto detrás que dependa de él.

## 13. Textos del menú

| VA | Archivo | Original | Nuevo |
|---|---|---|---|
| 0x485A7C (desplazamiento de `mov edx,[ecx*4+…]` en 0x485A79) | 0x85A7C | `78 02 6a 00` (0x6A0278) | `80 cc 71 00` (0x71CC80) |

Los textos originales de `.data` no se tocan.

## 14. Cabecera PE

La cabecera de `.rsrc` es la cuarta (índice 3) de la tabla de secciones, en 0x120 + 24 + 0xE0 + 3×40 = 0x290.

| Campo | Archivo | Original | Nuevo |
|---|---|---|---|
| VirtualSize | 0x298 | `40 68 00 00` (0x6840) | `00 70 00 00` (0x7000) |
| Characteristics | 0x2B4 | `40 00 00 40` | `60 00 00 60` (añade CNT_CODE 0x20 y MEM_EXECUTE 0x20000000) |

No cambian SizeOfImage ni CheckSum (que vale 0 y Windows no comprueba en un .exe).

## 15. Archivos de datos: .ini y .bmp

El juego instalado guarda `scripts/` e `images/` dentro de `p2arch0_spa.cpr` (cabecera `ASCARON_ARCHIVE V0.9`) y **lee primero los archivos sueltos** que estén junto al .exe. El mod añade estos archivos, con el diseño 1280 preparado para la mayor resolución de la lista (en la lista por defecto, 2560x1440):

| Archivo | Sección/clave | Valor |
|---|---|---|
| accelMap.ini | [SCREEN2] Size | `2560 1440` |
| accelMap.ini | [ANIM2] Frame0 | `30024 0 0 0 0 2560 1440 0` |
| textures.ini | [TEX9] TextureFile / OffsetNSize0 | `images/HauptscreenE1280.bmp` / `0 0 284 840` |
| textures.ini | [TEX11] TextureFile / OffsetNSize0 | `images/HauptscreenA1280.bmp` / `0 0 2276 42` |
| textures.ini | [TEX30024] TextureFile / OffsetNSize0 | `images/Vollansichtskarte1280.bmp` / `0 0 2560 1440` |
| screenGame.ini | [ANIM42] Frame0 | `11 0 0 0 0 2276 42 0` |
| screenGame.ini | [ANIM44] Frame0 / Pos | `9 0 0 0 0 284 840 0` / `2276 600` |

Las líneas se buscan por sección y clave, no por números sueltos: el script del repositorio sustituía «740», «996» o «424» en todo el archivo y estropeaba otras líneas («3740 27 68», «424 0 53 61»…). Se conservan los caracteres Latin-1 y los finales de línea CRLF.

Imágenes BMP de 8 bits con paleta (se conserva la paleta original):

| Imagen | Tamaño | Cómo se hace |
|---|---|---|
| HauptscreenA1280.bmp (barra superior) | (ancho máx − 284) × 42 | se conservan 20 px de adorno en cada extremo y se repite el centro |
| HauptscreenE1280.bmp (panel) | 284 × (alto máx − 600) | estirado (vecino más cercano) |
| Vollansichtskarte1280.bmp (mapa completo) | ancho máx × alto máx | estirado |

Mientras se juega, `resize` recorta la barra y el panel a la resolución real (se ve la parte izquierda o superior de la imagen).

## 16. Registro de Windows y P2.CFG

- **Registro:** `FUN_004299c0` lee `HKLM\SOFTWARE\Ascaron\Patrizier 2` (en Windows de 64 bits o Wine, `…\WOW6432Node\…`). Son 6 valores, `"<ancho>x<alto>x<bits>"` = `OK` / `UNTESTED` / `INAVAILABLE`. El `select` nuevo ya no depende de ellos para la resolución. La profundidad de color sigue usando `FUN_00429710`, que sí los consulta. Por eso se incluye `activar_resoluciones.reg`, que los pone en `OK`; en tu prefijo de Wine ya estaban así.
- **P2.CFG:** `[OPTIONS] AUFLOESUNG=<índice>` y `FARBTIEFE=<profundidad>`. Se leen en 0x483AE4 con `GetPrivateProfileInt` y se escriben en 0x484E55. Guardan el índice en la lista nueva: por ejemplo, `AUFLOESUNG=5` es 1920x1080 en la lista por defecto. **Si cambias la lista y el índice guardado queda fuera, `select` lo acota a la última resolución.**

## 17. Lista completa de bytes cambiados

Comparación de `originales/Patrician3.exe` con `mod/Patrician3_menu_9_resoluciones/Patrician3.exe`:

| Archivo | VA | Bytes | Qué es |
|---|---|---|---|
| 0x000298 | — | 2 | VirtualSize de .rsrc |
| 0x0002B4, 0x0002B7 | — | 1 + 1 | Characteristics de .rsrc |
| 0x02838B | 0x42838B | 1 | `je` → `jmp` (apartado 12) |
| 0x029540 | 0x429540 | 5 | jmp select |
| 0x0295F0 | 0x4295F0 | 5 | jmp setdepth |
| 0x0296D0 | 0x4296D0 | 5 | jmp available |
| 0x029760 | 0x429760 | 5 | jmp arrows |
| 0x029880 | 0x429880 | 5 | jmp next |
| 0x0298D0 | 0x4298D0 | 5 | jmp prev |
| 0x04A76D | 0x44A76D | 67 | sitio 1 |
| 0x0506B1 | 0x4506B1 | 4 | `cmp 0x400` → `cmp -1` |
| 0x0506C0 | 0x4506C0 | 12 | NOP × 6 + jmp resize + NOP |
| 0x050BD6 | 0x450BD6 | 4 | `cmp 0x400` → `cmp -1` |
| 0x050BE1 | 0x450BE1 | 2 | NOP NOP |
| 0x050DDC | 0x450DDC | 4 | `sub 0x400` → `sub -1` |
| 0x053D56 | 0x453D56 | 66 | sitio 2 |
| 0x05997B | 0x45997B | 61 | sitio 3 |
| 0x085A7C | 0x485A7C | 3 (de 4) | tabla de textos |
| 0x0869E7 | 0x4869E7 | 65 | sitio 4 |
| 0x08A9FB | 0x48A9FB | 66 | sitio 5 |
| 0x050757 | 0x450757 | 5 | jmp mapsec (apartado 23) |
| 0x2D3880–0x2D39F8 | 0x71C880… | 376 | código nuevo |
| 0x2D3BFC | 0x71CBFC | 4 | N |
| 0x2D3C00… | 0x71CC00… | 8·N | tabla de tamaños |
| 0x2D3C80… | 0x71CC80… | 4·N | punteros a textos |
| 0x2D3CC0… | 0x71CCC0… | 12·N | textos |

Nada más del fichero cambia: tamaño, resto de código, datos y recursos quedan idénticos.

Comprobaciones previas que hace el parcheador (`src/patcher.rs`, `patch_exe`):
- Cada sitio contiene todavía los bytes originales (constantes `HOOKS`, `SITES`, `SMALL_PATCHES` y `RESIZE_HOOK_ORIG`).
- Los 0x7C0 bytes de la cola de .rsrc son todos cero.
- Existe la sección `.rsrc`.
- Si algo no coincide, se niega a parchear («¿Es la versión 1.13 de FX sin modificar?»).

Después relee el resultado (`verify_exe`): N, la tabla, los textos, los 6 desvíos y el código.

## 18. Cómo se probó

1. Copia completa de la instalación en `/tmp/p3test/game` (la instalación real no se tocó). Se copiaron encima el .exe parcheado y `scripts/` e `images/`.
2. `Xvfb :99 -screen 0 2560x1600x24`, y `wine explorer /desktop=p3test,2560x1600 'Z:\tmp\p3test\game\Patrician3.exe'` con `WINEPREFIX=~/Games/patrician3/prefix`.
3. Intro saltada con clics y espacio. Menú principal → Opciones.
4. Resultados:

| Prueba | Resultado |
|---|---|
| Menú de Opciones, recorriendo la lista con − y + | Las 9 resoluciones; «−» apagado en 800x600 y «+» en 2560x1440 (`pruebas/menu_ampliado_9_resoluciones.png`) |
| `AUFLOESUNG=5` | El menú abre en «1920 x 1080» |
| Un jugador → Jugar a 1600x900 | Barra, columna y panel correctos (`pruebas/ampliado_1600x900.png`). En el primer intento el panel salía negro (vfunc 0x64); se corrigió con 0x78 |
| Dentro de la partida → Opciones → 2560x1440 → OK | Se aplica al momento y todo se ve bien (`pruebas/ampliado_2560x1440.png`) |
| Dentro de la partida → 1280x720 | Correcto (`pruebas/ampliado_1280x720.png`) |
| `.exe` generado por la herramienta | Idéntico byte a byte (`cmp`) al probado |

5. Después la persona lo probó en su instalación: «Funciona perfecto».

## 19. Cómo reproducirlo a mano

Con un editor hexadecimal, sobre una copia de `Patrician3.exe` 1.13 FX (SHA-256 arriba):

1. En 0x298 escribe `00 70 00 00`; en 0x2B4 escribe `60 00 00 60`.
2. En 0x2D3880 pega los 376 bytes de `asm/cave.hex` (o `asm/cave.lst`).
3. En 0x2D3BFC escribe N (u32). En 0x2D3C00 escribe N pares {ancho, alto} (u32 little-endian; el primero, 800/600). En 0x2D3C80, N punteros `0x71CCC0 + i*12`. En 0x2D3CC0, los textos de 12 bytes rellenos con ceros.
4. Los 6 saltos del apartado 10 y el de 0x4506C6.
5. Los 5 bloques del apartado 11 (bytes en `SITES`).
6. Los cambios del apartado 12 y el del apartado 13.
7. Prepara `scripts/` e `images/` como en el apartado 15 y cópialos junto al .exe.

Es más cómodo con la herramienta: `patrician3-resoluciones --instalar <carpeta>`, o la ventana. Para cambiar el código: edita `asm/cave.S`, ensambla con

```
as --32 -o cave.o cave.S
ld -m elf_i386 -e 0 -Ttext=0x71c880 --oformat binary -o cave.bin cave.o
truncate -s <cave_end> cave.bin
```

y copia los bytes, en hexadecimal, a `asm/cave.hex` (la herramienta los incluye al compilar). Si cambian las posiciones internas, actualiza los desplazamientos `to` de `HOOKS` y el `+0xd3` de `resize`.

## 20. Cómo deshacerlo

- Si se instaló con la herramienta, los originales están en `respaldo_resoluciones/` dentro de la carpeta del juego: copia `Patrician3.exe` de vuelta y borra `scripts/` e `images/` sueltos (el juego vuelve a usar los del `.cpr`).
- Si se copió a mano, restaura tu `Patrician3.exe` y borra esas dos carpetas.
- El registro no hace falta tocarlo.

## 21. Límites conocidos y siguientes pasos

- **Mapa a pantalla completa:** resuelto en el apartado 23. Cada resolución carga su propia textura del mapa (estirada desde el original 4:3), y todas se cargan al abrir la partida. Con listas grandes (por ejemplo 16 resoluciones con 3840x2160) son unos 38 millones de píxeles de texturas de mapa: no se ha podido probar aquí. Si el juego va justo de memoria, conviene una lista más corta.
- **Adorno derecho de la barra superior:** como la barra se recorta por la derecha, a resoluciones menores que la mayor se pierde el adorno del extremo.
- **Más de 2560x1440:** la herramienta permite hasta 3840x2160, pero solo se ha probado hasta 2560x1440. Las texturas grandes (barra de 3556 px, mapa de 3840×2160) dependen de lo que acepte el motor.
- **Mínimo 1024x720:** el panel necesita alto − 600 > 0.
- **Máximo 16 entradas:** espacio reservado en la cola de `.rsrc`; caben unas 40 si se reordena.
- **Profundidad de color:** sigue dependiendo del registro (FUN_00429710); el `.reg` lo cubre.
- **Solo la versión 1.13 de FX en español:** otras versiones (por ejemplo GOG, documentada en p3modding.github.io) tienen otras direcciones. El parcheador se niega si no reconoce los bytes.

## 22. Historia: del método del repositorio al menú ampliado

1. **Repositorio original:** cambiaba los 4 sitios `mov 0x400/0x300` (se saltaba el de 0x44A78A) y `cmp 0x500` → nuevo ancho. Era la casilla 1024x768 con el diseño 1280, editando los .ini por sustitución de texto. Una sola resolución nueva, y la casilla 1280x1024 quedaba rota.
2. **Primera versión de este mod:** dos resoluciones nuevas.
   - La casilla 1280 se sustituye con el diseño 1280 (la que ya funcionaba en el repositorio).
   - La casilla 1024 se sustituye con el diseño 1024, cambiando `cmp 0x400` y `sub 0x400` por su nuevo ancho.
   - Se cambian los textos del menú en su sitio y los 5 sitios casilla → tamaño.
   - Probado: 1920x1080 y 2560x1440.
3. **Menú ampliado (actual):** descubrir que el tamaño del marco está en rectángulos de memoria (apartado 5) permitió un solo diseño que se ajusta en tiempo real, y con él una lista de hasta 16 resoluciones.

## 23. Mapa a pantalla completa: una sección y una textura por resolución

### 23.1 El problema
La persona lo vio a 3440x1440: el mapa a pantalla completa (la carta de navegación) solo funcionaba en una zona 16:9, y en el resto de la pantalla el mapa se repetía sin funcionar. En la copia del juego se reprodujo a 2560x1080: el mapa salía recortado por abajo (`pruebas/mapa_antes_2560x1080_recortado.png`).

### 23.2 Qué es ese mapa y cómo lo dibuja el juego (probado en el juego)
- Es la «pantalla» de `accelMap.ini`. `FUN_00450620` la vuelve a cargar en cada cambio de modo. En la rama del diseño grande (0x450757) hace `push 2` (número de sección), construye el nombre `./scripts/accelMap.ini` (`FUN_00650b21`) y llama a `DAT_006f3148->vfunc 0x08(nombre, sección)`, que lee `[SCREEN2]` y el fondo `[ANIM<AnimBGID>]`.
- `[SCREEN2] Size=ancho alto`: **las ciudades y los clics se colocan escalando a este tamaño.**
- `[ANIM2] Frame0=30024 0 0 0 0 ancho alto 0`: dibuja la textura 30024 **tal cual, sin escalar**: si la textura es más grande se recorta, si es más pequeña no llena la pantalla.
- `textures.ini [TEX30024] OffsetNSize0`: zona de la imagen BMP que forma la textura; tampoco escala la imagen.
- La textura se carga porque está en `scrollmaps.ini [TEXLIST30000]` (la lista de texturas de la carta de navegación; `[Navmap0]` usa también `TEX16036 Vollansichtskarte.bmp`).

Pruebas en la copia del juego, a 2560x1080:

| Size | Imagen | Resultado |
|---|---|---|
| 2560x1440 | 2560x1440 | ciudades bien colocadas, pero el mapa se corta por abajo |
| 2560x1080 | 2560x1440 (con rayas de control) | la imagen se recorta y las ciudades se comprimen en vertical: desalineadas |
| 2560x1080 | **2560x1080** | **mapa entero y ciudades en su sitio** (Lübeck en la costa alemana, Londres en Inglaterra) (`pruebas/mapa_2560x1080.png`) |

**Regla:** la imagen, el fotograma y `Size` deben medir exactamente lo mismo que la pantalla. Una sola imagen no sirve para varias resoluciones.

### 23.3 La solución
1. **Código nuevo `mapsec`** (VA 0x71C9BC, 60 bytes, en `asm/cave.S`). Desvío en 0x450757: `6a 02 51 8b cc` (`push 2; push ecx; mov ecx,esp`) pasa a `jmp 0x71C9BC`. La rutina:
   ```asm
   mov eax,[0x6E27D0] ; mov edx,[0x6E27D4]       ; ancho y alto actuales
   xor ecx,ecx
   bucle: cmp ecx,[N] ; jae no_hay
          cmp eax,[ecx*8+tabla]   ; jne sig
          cmp edx,[ecx*8+tabla+4] ; je hallado
   sig:   inc ecx ; jmp bucle
   no_hay: mov ecx,-1                             ; → sección 2 (la original)
   hallado: lea eax,[ecx+3]                       ; sección 3+i
          push eax ; push ecx ; mov ecx,esp        ; lo mismo que hacía el original
          push 0x45075C ; ret                      ; volver
   ```
   `EAX`, `EDX` y `ECX` no se usan después (el `push ecx` original solo reserva sitio para la cadena).
2. **accelMap.ini:** para cada resolución `i ≥ 1` se añaden `[SCREEN(3+i)]` (`Size=W H`, `AnimBGID=3+i`) y `[ANIM(3+i)]` (`Frame0=(30100+i) 0 0 0 0 W H 0`, con el mismo temporizador que ANIM2). `[SCREEN2]/[ANIM2]` vuelven a los valores originales (1280 1024).
3. **textures.ini:** se añade `[TEX(30100+i)] TextureFile=images/Vollansichtskarte_WxH.bmp, OffsetNSize0=0 0 W H` por resolución. `[TEX30024]` vuelve a `0 0 1280 1024`.
4. **scrollmaps.ini** (el original está en `p2arch0_spa.cpr`; la copia incluida en `originales/scripts/` sale de tu instalación): en `[TEXLIST30000]` se suman los IDs 30101… a `IDs=` y a `Count=` (31 + N−1).
5. **Imágenes:** `Vollansichtskarte_WxH.bmp` por resolución, hecha estirando el mapa original de 2400x1800 (4:3) al tamaño exacto. Es la misma deformación que ya hacía el juego original (2400x1800 → 1280x1024). `Vollansichtskarte1280.bmp` vuelve a su tamaño original para no gastar memoria.

### 23.4 Probado
En la copia del juego:

| Prueba | Resultado |
|---|---|
| Partida a 2560x1080 | mapa a pantalla completa, ciudades alineadas |
| Cambiando a 1600x900 dentro de la partida | `mapsec` carga su sección al momento (`pruebas/mapa_1600x900.png`) |
| Archivos generados por la herramienta, partida a 1280x720 | correcto (`pruebas/mapa_1280x720.png`) |
| `.exe` de la herramienta | idéntico byte a byte al probado |

**Sin probar aquí:** 3440x1440 y 3840x2160. La pantalla virtual con renderizado por software se atasca con texturas tan grandes. Hay que comprobarlo en tu ordenador.

> El apartado 24 cambia dos cosas de este: la imagen ya no se estira (mapa centrado con marco negro) y se corrige además la carta de navegación.

## 24. Ultrapanorámico: mapa centrado con marco y carta de navegación sin repetición

Dos problemas que la persona vio a 3440x1440 (foto `attachments/picture-1.png` del proyecto):
1. El mapa a pantalla completa del apartado 23 salía **estirado** (el mapa es 4:3).
2. En la **carta de navegación** (la vista con nombres de ciudades, barra superior y columna derecha) el mapa se acababa a los 2400 px y **se repetía** en el resto de la pantalla, sin funcionar.

La sección `.rsrc` pasa a ser también escribible (Characteristics `0x60000060` → `0xE0000060`), porque el código nuevo guarda allí valores en tiempo de ejecución.

### 24.1 Mapa a pantalla completa: escala uniforme y centrado
- `FUN_00428210` calcula la escala: `[obj+0x268] = Size.ancho / 2400.0` y `[obj+0x270] = Size.alto / 1800.0` (constantes `0x66D4D0` = 2400.0 y `0x66D4C8` = 1800.0).
- Tres sitios convierten coordenadas del mundo en coordenadas de pantalla:

  | Sitio | Qué coloca | Fórmula original |
  |---|---|---|
  | 0x4284E0–0x42850E (`FUN_00428260`) | ciudades | `x = wx * escalaX` |
  | 0x428DAA / 0x428DDE | barcos (guardados en `obj+0x254/+0x258`) | `x = wx*escalaX + 0.5` |
  | 0x428E1E / 0x428E53 | marcas | igual que los barcos |

- Si `Size` es menor que la pantalla, el motor ya centra la imagen, pero las ciudades no se desplazan: probado, salían a la izquierda.
- **Cambio:**
  - Desvío en 0x428210 (`83 ec 08 db 41` → `e9 0f 48 2f 00`, `jmp scaleset` en 0x71CA24). Calcula `s = min(W/2400, H/1800)` con `fcomi`, pone `escalaX = escalaY = s` y guarda los desplazamientos como dobles: `offX+0.5` en 0x71CBC0, `offY+0.5` en 0x71CBC8, `offX/s` en 0x71CBD0 y `offY/s` en 0x71CBD8, con `offX = (W − 2400s)/2` y `offY = (H − 1800s)/2`.
  - En 0x428DB0, 0x428E24 (x) y 0x428DE4, 0x428E59 (y), `fadd qword [0x66D4D8]` (0.5) pasa a `fadd qword [0x71CBC0 / 0x71CBC8]`.
  - En 0x4284E6 y 0x428500, la pareja inútil `fstp qword [esp+34/38]; fld qword [esp+34/38]` (8 bytes) pasa a `fadd qword [0x71CBD8 / 0x71CBD0]; nop; nop`, así que `x = (wx + offX/s) * s`. Se comprobó que esos huecos de la pila se vuelven a escribir antes de leerse.
  - `Size` y el fotograma siguen siendo W×H (pantalla entera, sin el centrado del motor). La imagen `Vollansichtskarte_WxH.bmp` es un lienzo W×H del color más oscuro de la paleta, con el mapa escalado a 2400s × 1800s en (offX, offY) (`map_canvas` en `src/patcher.rs`).
- **Probado** a 2560x1080 con los archivos de la herramienta: mapa centrado con marco negro y ciudades en su sitio (`pruebas/mapa_centrado_2560x1080.png`).
- **Error durante la prueba:** el primer intento rompió el juego con un fallo de página al escribir en 0x71CBE0, porque `.rsrc` no permitía escribir. Se corrigió con el permiso de escritura indicado al principio de este apartado.

### 24.2 Carta de navegación: margen negro, desplazamiento limitado al mapa
- `FUN_00471780` dibuja la carta. Copia la textura de fondo (`TEX16036`, `images/Vollansichtskarte.bmp`, 2400x1800, cargada por `BGTexID` en `FUN_00470ef0`) a 1:1 desde la posición de desplazamiento (`obj+0x29E4/+0x29E6`), con el tamaño de la vista (`obj+0x2C/+0x30` = ancho − 284, alto − 42). Si la vista es más grande que la textura, esta se repite.
- **Intento 1** (código `navclamp`, 0x71C9F8, que se queda en el binario pero sin usar): limitar la vista a 2400x1800. La carta ya no se repetía, pero el resto no se limpiaba y se veía la ciudad de detrás.
- **Solución:**
  - La textura lleva un **margen negro** a la derecha y abajo hasta la vista más grande de la lista: `TEX16036 OffsetNSize0 = max(2400, Wmax−284) × max(1800, Hmax−42)`, con la imagen original (sacada de `p2arch0_spa.cpr`) arriba a la izquierda (`chart_pad`). Las ciudades no se mueven, porque sus coordenadas empiezan en la esquina superior izquierda.
  - El desplazamiento se limitaba con el tamaño de la textura. Probado: con margen se podía llegar hasta la zona negra (`pruebas/carta_margen_sin_limite_prueba.png`). Sus dos únicas consultas, `call 0x410580` en 0x4751F8 (desplazar) y 0x4760E7 (centrar en un punto), pasan a llamar a `chartsize` (0x71CAC3; `e8 c6 78 2a 00` y `e8 d7 69 2a 00`). Esta rutina llama al original y recorta el resultado a 2400x1800.
  - Así el desplazamiento se detiene en el borde del mapa (probado, `pruebas/carta_navegacion_limite_2560x1080.png`). Con una vista más ancha que 2400, el desplazamiento queda en 0 y el resto de la vista muestra el margen negro.
- La carta queda **pegada a la izquierda** con el negro a la derecha, no centrada: sus ciudades, barcos y rutas se dibujan sin sumar la posición de la vista, y centrarla obligaría a cambiar muchos más sitios.

### 24.3 Resumen
- Código nuevo: 630 bytes (0x71C880–0x71CAF6).

  | Rutina | Desplazamiento | VA |
  |---|---|---|
  | mapsec | +0x13C | 0x71C9BC |
  | navclamp (sin usar) | +0x178 | 0x71C9F8 |
  | scaleset | +0x1A4 | 0x71CA24 |
  | chartsize | +0x243 | 0x71CAC3 |

- Datos en tiempo de ejecución en 0x71CBC0–0x71CBE8.
- El `.exe` de la herramienta es idéntico byte a byte al probado.
- **Sin probar aquí:** anchos de más de 2560 (3440x1440, 3840x2160). En la pantalla virtual de pruebas el juego no pasa de la carga con esos anchos; ya ocurría antes de estos cambios con la lista de 16 de la persona.

## 25. Tecla M para abrir y cerrar el mapa

### 25.1 Cómo gestiona el juego los atajos
- El juego guarda un byte por tecla en `0x6E26B0 + código de tecla virtual` (bloque de 0x40 dwords que se pone a cero con `rep stos` al abrir pantallas). Por ejemplo, F6 (0x75) = 0x6E2725, F7 (0x76) = 0x6E2726 y F12 (0x7B) = 0x6E272B.
- En el bucle de la partida (función de la vtable 0x66F6BC, desde 0x44A3F0), cada botón de la fila de iconos comprueba primero si se ha pulsado (`FUN_0041c470`). Si no, comprueba si acepta atajos (`vfunc 0x38`) y si su tecla está pulsada:
  - Para el botón del mapa (`obj+0x1608`), la tecla es **F12**. 0x44B0EA lee el byte, lo «envejece» (`(b>>1 & 0x7E) | (b & 0xFE)`) y, si no era cero, salta a 0x44B24D. Allí limpia todas las teclas y manda el comando 200 (`FUN_00536d00` + `FUN_0054c050`), que abre el mapa.
- En la pantalla del mapa (`FUN_00428260`…), 0x428A43 lee el mismo byte de F12 y lo suma a la marca de cierre (`obj+0x24C`).
- Probado: F12 abre y cierra el mapa a pantalla completa.

### 25.2 El cambio
- Dos rutinas nuevas, `mkey_open` (0x71CAF6) y `mkey_close` (0x71CB13). Cada una hace:
  ```asm
  mov al,[0x6E26FD]        ; byte de la tecla M (VK 0x4D)
  or  [0x6E272B],al        ; se suma al de F12
  mov byte [0x6E26FD],0
  mov al,[0x6E272B]        ; la instrucción original sustituida
  push 0x44B0EF / 0x428A48 ; volver
  ret
  ```
- Desvíos:

  | VA | Original | Nuevo |
  |---|---|---|
  | 0x44B0EA | `a0 2b 27 6e 00` | `e9 07 1a 2d 00` |
  | 0x428A43 | `a0 2b 27 6e 00` | `e9 cb 40 2f 00` |

- Así la M se comporta exactamente como F12 (mismas condiciones y misma limpieza), y no reabre el mapa al cerrarlo.
- El código nuevo ocupa ahora 688 bytes (0x71C880–0x71CB30).

### 25.3 Probado
En la copia del juego, a 2560x1080, con el `.exe` idéntico al de la herramienta (`pruebas/tecla_M_abrir_cerrar.png`): M abre el mapa y M lo cierra. Igual que con F12, la tecla no hace nada mientras hay un aviso del juego en pantalla.

### 25.4 Corrección: M abre la carta de navegación interactiva
La persona quería que M abriera la **carta de navegación** (la vista interactiva que aparece al hacer clic en el minimapa en modo mar), no el mapa a pantalla completa (F12). 25.1–25.3 describen esa primera versión; lo vigente es esto:
- **Cómo la abre el juego** (clic en el minimapa en modo mar, 0x493D65–0x493DBA):
  - opcionalmente `carta->CentrarEn(x, y)` (0x4760A0);
  - si `!carta->Visible()` (`FUN_00406880`), llama a `carta->vfunc 0xCC(1)` (mostrar) y `vfunc 0x34(1)` (activar), con `carta = [0x6F34C0]` (CNavMap);
  - y a `ciudad->vfunc 0xCC(0)` y `vfunc 0x34(0)`, con `ciudad = [0x70882C]`.
  - Para volver a la ciudad hace lo contrario (0x493E1C–0x493E53).
- **`mkey_open`** (0x71CAF6), en el mismo desvío de 0x44B0EA:
  - si el byte de M (0x6E26FD) está activo, lo borra;
  - mira si la carta está visible y alterna: muestra la carta y oculta la ciudad, o al revés (con `pushad`/`popad`);
  - después ejecuta la instrucción original (`mov al,[0x6E272B]`, F12) y vuelve a 0x44B0EF.
  - F12 sigue abriendo el mapa a pantalla completa como siempre.
- **`mkey_close`** (ahora en 0x71CB67): en el mapa a pantalla completa, M lo cierra como F12. Desvío en 0x428A43: `e9 1f 41 2f 00`.
- El código nuevo ocupa 772 bytes (0x71C880–0x71CB84).
- **Probado** en la copia del juego a 2560x1080 (`pruebas/tecla_M_carta_navegacion.png`):
  - M abre la carta (y el minimapa pasa a la vista del mar);
  - otra M vuelve a la ciudad;
  - una tercera M la abre de nuevo.
  - El `.exe` de la herramienta es idéntico byte a byte al probado.

### 25.5 La tecla M ya no es opcional
- Hasta la 2.5.0, los dos desvíos de la tecla M (0x44B0EA y 0x428A43, en `M_KEY_PATCHES`) solo se escribían si la persona marcaba la casilla «Tecla M» (o no usaba `--sin-tecla-m`).
- Desde que los atajos se pueden cambiar (§31), la casilla y `--sin-tecla-m` ya no existen: la tecla M se instala siempre y su tecla se elige en «Atajos de teclado». `verify_exe` comprueba los dos desvíos.
- Un `.exe` instalado con una versión anterior sin la tecla M se reinstala igual: reinstalar siempre parte del `.exe` original guardado en la copia de seguridad, y `recover_original` restaura esos dos sitios.

## 26. Herramienta para cualquier persona: carpeta del juego, copia de seguridad obligatoria y restauración

El repositorio ya no lleva archivos del juego. La herramienta los lee de la instalación de cada persona:

- **Archivo empaquetado `p2arch0_spa.cpr`** (`ASCARON_ARCHIVE V0.9`):
  - Estructura: desde 0x20, bloques `{tamaño_bloque (0x1000), usado, número, tamaño_datos}` seguidos de entradas `{desplazamiento, tamaño, marca, nombre\0}` y de `tamaño_datos` bytes de datos. El siguiente bloque está en `bloque + tamaño_bloque + tamaño_datos`. Marca 1 = guardado tal cual.
  - En la 1.13 FX, `p2arch0_spa.cpr` contiene `scripts\accelMap.ini`, `screenGame.ini`, `textures.ini`, `scrollmaps.ini`, `images\HauptscreenA1280.bmp`, `HauptscreenE1280.bmp`, `Vollansichtskarte.bmp` (2400x1800) y `Vollansichtskarte1280.bmp`. Este último mide 1280x1024; el «original» de 2400x1800 del repositorio de referencia era otro archivo. Los mapas por resolución se hacen ahora a partir de `Vollansichtskarte.bmp`.
  - Implementación: `archive_index` / `archive_read` en `src/patcher.rs`.
- **Orden para leer un original** (`GameFolder.original`):
  1. el archivo empaquetado (las copias sueltas pueden ser de otro mod);
  2. la copia guardada por una instalación anterior;
  3. el archivo suelto, salvo que lo creara la herramienta.
- **Programa original** (`original_exe`): la copia de seguridad si existe; si no, el `Patrician3.exe` de la carpeta.
  - Si ese programa ya contiene el código de este mod (copiado a mano, sin copia de seguridad), `recover_original` lo deshace: vuelve a poner los bytes originales de las 33 regiones que cambia cualquier versión del mod (`UNPATCH_REGIONS`) y pone a cero la cola de `.rsrc`.
  - El resultado debe coincidir exactamente con la huella SHA-256 de la 1.13; si no coincide, no se usa y la herramienta pide reinstalar el juego.
- **Copia de seguridad obligatoria** (`install`): antes de escribir nada, cada archivo que se va a cambiar se copia a `respaldo_resoluciones/` y se relee para comprobar que la copia es idéntica. El resultado se apunta en `manifiesto.txt`: `copiado` si se guardó y `nuevo` si no existía.
  - Si algo falla, se para **sin haber cambiado nada**.
  - Una reinstalación no sustituye los originales ya guardados.
  - Con un mod anterior copiado a mano: la copia guarda el programa original reconstruido, y los archivos sueltos de ese mod (incluidos sus mapas `Vollansichtskarte_*.bmp`) quedan como `nuevo`.
- **Restaurar** (`restore`): devuelve los `copiado`, borra los `nuevo`, borra la copia y quita las carpetas que queden vacías.
- **Probado:**
  - En una copia de la instalación real con Wine, que ya tenía un mod copiado a mano: instalar reconstruye el exe original (huella 124ea87f…), el juego funciona a 2560x1080 con la tecla M, y restaurar deja el exe original sin carpetas `scripts/`, `images/` ni `respaldo_resoluciones/`.
  - La autoprueba de la herramienta hace lo mismo sobre una carpeta de prueba con archivos sueltos.
- **Aviso** en la ventana y en el README: elegir una resolución que el monitor o la tarjeta gráfica no admiten hace que el juego se cierre al empezar o cargar la partida.

## 27. Menú principal a la resolución elegida

### 27.1 Cómo pinta el juego (descubierto en esta fase)
- El juego cambia a 800x600 para los menús. Usa la estructura de modo global `0x6E2660` (ancho en `0x6E2668` y alto en `0x6E266C`, puestos a 800/600 en 0x48A0AC) y fija 800x600 en 0x453C18 (`FUN_00453a70`, al empezar o cargar partida) y en 0x4850CF (Opciones dentro de la partida). Todo pasa por `FUN_004117a0(hwnd, modo)`.
- Las pantallas de menú (`mplayer.ini`, `options.ini`…) tienen `Size=800 600`. `FUN_00409a20` las centra si el ancho de pantalla (`0x6E27D0`) no es 800.
- **Cada fotograma**, el juego pinta en una superficie *offscreen* del renderizador (`ddraw_dll.dll`, «sgl»): fuente −1. Después, en 0x40D6C0, la copia al búfer trasero (destino −3) con `sgl_Blt_RC(NULL)` y hace `sgl_SwapBuffer(2)`. La copia solo actualiza lo que ha cambiado, así que el búfer trasero no siempre contiene el fotograma completo.
- En `ddraw_dll.dll` (cargada en 0x5000000):
  - fuente actual en `base+0x6E980` y destino actual en `base+0x6E984`;
  - objeto tipo 4 = superficie DirectDraw, con `IDirectDrawSurface*` en `+0x48`; la *offscreen* es tipo 3 (imagen en memoria);
  - `IDirectDraw` (versión 1) en `base+0x69220`;
  - `base = [0x6CE4F8] − 0xF380` (puntero a `sgl_Blt_RC`).
- **Ratón:** `OnMouseMove` (0x415A90) calcula `cursor = punto * 0x6E27D0 / 0x6DE63C` (ancho lógico / ancho de ventana). Los cursores son `0x6DE640` (x) y `0x6DE638` (y).
- `sgl_SetScreenDimensions` (`FUN_004103f0`) no desplaza el dibujo 2D (probado).

### 27.2 Solución (`asm/menu.S` en 0x71D000; el menú ocupa los primeros 930 bytes)
`.rsrc` crece 0x1000 bytes: `VirtualSize` y `SizeOfRawData` pasan a 0x8000 y `SizeOfImage` a 0x31E000. El archivo pasa a medir 0x2D5000.
- **`setmode`** (entrada de `FUN_004117a0`, `a1 b0 27 6e 00` → `jmp`):
  - Si se pide 800x600, lee `AUFLOESUNG` de `.\P2.CFG` (`GetPrivateProfileIntA`, con los textos del propio juego) y toma `tabla[índice]`.
  - Si su ancho es mayor que 800, copia el modo con W×H y llama al original. Si falla, vuelve a probar con 800x600.
  - Si funciona, entra en **modo menú**: `0x6E27D0/D4 = 800/600` (lógico, sin centrado de pantallas), calcula `s = min(W/800, H/600)` en 16.16, el tamaño ampliado y el desplazamiento (`OX`, `OY`), y pone el cursor en el centro.
  - En cualquier cambio de modo libera nuestra superficie.
- **`present`** (sustituye `call sgl_Blt_RC` en 0x40D6E1), solo en modo menú y con destino DirectDraw:
  1. Crea (o recrea, si `IsLost`) una superficie DirectDraw propia del tamaño de la pantalla (`IDirectDraw::CreateSurface`, `DDSCAPS_OFFSCREENPLAIN`).
  2. Cambia un momento la superficie del destino (`[obj+0x48]`) por la nuestra y llama al `sgl_Blt_RC` original. Así las actualizaciones parciales se acumulan en una superficie que nunca se alterna; sin esto el menú se veía con efecto túnel o en negro.
  3. `Blt` con `DDBLT_COLORFILL` a negro en el búfer trasero.
  4. `Blt` ampliado de nuestra superficie `(0,0,800,600)` al rectángulo centrado `(OX, OY, OX+800s, OY+600s)`.
  - Si el destino es el primario en ventana, o no es DirectDraw, hace la copia normal.
- **`mouse`** (entrada de `OnMouseMove`): en modo menú, `x = (punto.x − OX)·800/ancho_ampliado` e `y` igual, limitados a 0..799 / 0..599. Luego sigue sin el escalado del juego.
- Al empezar partida, `FUN_00453a70` pide primero 800x600 (modo menú) y después la resolución de partida (sale del modo menú): la partida funciona como antes.
- **Pantalla de carga.** La imagen de espera al cargar o empezar partida (`mplayer.ini [ANIM52]`, textura 34 = `images/background/ladescreen.jpg`, 800x600) no pasa por el bucle de fotogramas: `FUN_0045b600` (llamada con `ecx = [0x6F325C]` desde 0x45754A, 0x4630AA, 0x46396A, 0x4645A6, 0x4BFEEF y 0x4D3858) la dibuja y la muestra al momento con su propio `call sgl_Blt_RC` (0x45B695) + `sgl_SwapBuffer(2)`. `FUN_00459100` (vfunc, puntero en el archivo 0x26FE3C) hace lo mismo en 0x459701. Esas copias iban 1:1 a la esquina de arriba a la izquierda. Los dos `call 0x40fa40` pasan a `call present`, con el mismo argumento (`NULL`): en modo menú se amplía y centra; fuera de él, `present` hace la copia original.

### 27.3 Probado (copia del juego con Wine, escritorio virtual de 2560x1600)
- 1920x1080:
  - menú principal ampliado 1,8× con bandas de 240 px (`pruebas/menu_opciones_y_partida_1920x1080.png`);
  - el ratón resalta la opción correcta;
  - Opciones → Cancelar;
  - Un jugador → Configuración → Jugar: la partida a 1920x1080 sin cambios;
  - Opciones dentro de la partida (ampliadas), Cancelar vuelve a la partida;
  - Abandonar → confirmación → menú principal ampliado.
- 2560x1080 (ultrapanorámico): menú principal centrado con bandas de 560 px (`pruebas/menu_principal_2560x1080.png`).
- Reinstalar, restaurar y reconstruir el original desde una copia a mano con el código nuevo funcionan. `recover_original` recorta los 0x1000 bytes añadidos y restaura `SizeOfImage`, `SizeOfRawData` y `VirtualSize`. El `.exe` de la herramienta es idéntico byte a byte al probado.
- **Error durante las pruebas:** al entrar en Opciones dentro de la partida el juego se cerraba. La superficie propia, creada en el menú, se usaba después de un cambio de modo. Se corrigió liberándola en cada cambio de modo y comprobando `IsLost`.

**Sin probar:** los vídeos dentro del juego a otras resoluciones, y otros modos del renderizador (ventana sin búfer trasero; ahí el código no actúa y el menú se ve como antes).

## 28. La herramienta, sin Godot (Rust)

Hasta la versión 1.0.0 la herramienta era un proyecto de Godot: había que descargar Godot para abrirla. Desde la 2.0.0 es **un único programa nativo** escrito en Rust, sin nada que instalar.

- **Código:**
  - `src/patcher.rs`: todo el parcheo, el mismo código que tenía `patcher.gd` traducido línea a línea.
  - `src/ui.rs`: la ventana, hecha con [egui](https://github.com/emilk/egui).
  - `src/main.rs`: la línea de órdenes.
  - El código máquina nuevo se lee al compilar de `asm/cave.hex` y `asm/menu.hex`.
- **Mismo resultado byte a byte.** Se instaló con las dos versiones (Godot y Rust) en copias idénticas del juego y se compararon todos los archivos con `diff -r`:
  - instalación nueva (5 resoluciones, hasta 3440 x 1440);
  - reinstalación sobre una ya instalada (copia de seguridad conservada);
  - juego con una versión anterior del mod copiada a mano (reconstrucción del original).

  Los tres casos son idénticos, también el programa ya probado en el juego. El registro de la línea de órdenes sale igual, salvo la cabecera que imprimía Godot.
- **Windows:** el `.exe` no necesita ninguna DLL aparte (enlace estático del entorno de ejecución).
  - Se compiló con `cargo build --release --target x86_64-pc-windows-gnullvm` (cadena llvm-mingw).
  - Se probó bajo Wine: la ventana y la instalación por línea de órdenes, con el mismo resultado byte a byte.
  - El flujo `.github/workflows/compilar.yml` compila Windows y Linux en GitHub y adjunta los dos programas a cada versión etiquetada (`v*`).
- **Selector de carpeta:** el diálogo nativo del sistema (biblioteca `rfd`).
- **Línea de órdenes:** las mismas opciones que antes (`--instalar`, `--restaurar`, `--resoluciones`), ahora sobre el propio programa. En Windows el programa no abre consola al hacer doble clic; desde una consola, escribe el registro en ella.

## 29. Saltar los vídeos de inicio

- Al arrancar, el juego lanza `binkplay.exe trailer.bik Intro_1.bik Intro_2.bik Intro_3.bik … /d508` (con `/lowintro`, `/d408`). Con `Patrician3.exe /nointro` no lanza nada (probado con Wine mirando los procesos; issue #7).
- El código está en 0x48A166: `strstr([0x6F3E68], "/nointro")` (texto en 0x69DA30, función 0x63D500). Si lo encuentra, `jne 0x48A396` (0x48A17C, `0f 85 14 02 00 00`) se salta todo el bloque que prepara y lanza `binkplay.exe`.
- **El cambio** (`SKIP_INTRO_PATCHES`, función extra opcional): ese salto pasa a ser incondicional, `e9 15 02 00 00 90`. El juego arranca siempre como con `/nointro`, se abra como se abra.
- El otro `binkplay.exe` del programa (0x490E25) es el de los vídeos durante la partida y no se toca.
- Restauración: los bytes originales están en `UNPATCH_REGIONS` (archivo 0x8A17C). La autoprueba instala con la opción, reinstala sin ella (los bytes del juego quedan intactos) y restaura.
- **Sin probar en el juego** con el programa parcheado: se espera lo mismo que con `/nointro`.

## 30. Resoluciones que admite la pantalla

- **El fallo (issue #1).** El juego pide al sistema el tamaño exacto elegido. Si la pantalla no lo tiene en su lista, Wine registra `NtUserChangeDisplaySettings … returned -2` (`DISP_CHANGE_BADMODE`) y el juego se cierra.
- **La herramienta lee la lista** (`src/display.rs`):
  - Windows: `EnumDisplaySettingsW` sobre la pantalla principal, modo a modo.
  - Linux: `xrandr --query` (Wine saca de ahí sus modos, también con XWayland), solo la salida `primary` o, si no hay, todas las conectadas; sin los entrelazados. Si no hay `xrandr`, los `modes` de las salidas conectadas en `/sys/class/drm`.
  - Linux con el controlador Wayland de Wine (`winewayland.drv`, issue #24): los compositores anuncian por `wl_output` solo el modo actual, y con un solo modo `win32u` se inventa una lista fija (`default_sizes` en `dlls/win32u/sysparams.c`, 24 tamaños) y escala. Se quedan los que caben en la pantalla, comparando el lado largo con el largo, más el tamaño de la pantalla. Wine prueba los controladores en el orden de `HKCU\Software\Wine\Drivers` → `Graphics` (por defecto `mac,x11,wayland`), y se queda con el primero que tenga pantalla (`DISPLAY` para x11, `WAYLAND_DISPLAY` para wayland). El prefijo es la carpeta que contiene `drive_c`, por encima de la del juego, y su `user.reg` se lee al elegir la carpeta. Con 1920x1080, por ejemplo, 1280 x 800 solo está con X11, y 960 x 540, 1280 x 768, 1440 x 960 y 1920 x 800, solo con Wayland.
- **Qué hace con ella:** la lista por defecto deja fuera las que la pantalla no admite (800 x 600 se queda siempre). En la ventana salen en naranja, con una explicación al pasar el ratón. Si se marcan igualmente, se instala, pero el registro avisa. Lo mismo en la línea de órdenes. Si no se puede leer la lista, no se marca nada en naranja y la ventana lo dice.
- **Sin cambiar en el juego:** el programa sigue cerrándose si se elige un tamaño no admitido; evitar eso exigiría tocar el cambio de modo de partida (`FUN_00453a70` / `FUN_004117a0`) y probarlo en el juego.

## 31. Atajos de teclado personalizables

- **Cómo lee el juego las teclas.** Al pulsar una tecla, 0x415945 hace `or [0x6E26B0 + VK], 3`. Cada atajo lee su byte por dirección fija, lo «envejece» y lo borra. Pausa es distinta: el manejador de teclas de la pantalla de juego (0x44B360) compara el código de la tecla con 0x13.
- **Qué hace cada uno:**

  | Atajo | VK | Dónde | Qué abre |
  |---|---|---|---|
  | Pausa | 0x13 | `cmp esi,0x13` en 0x44B76D, 0x44B844 y 0x44B86D | comando 0xC9 con 4; las mismas líneas tratan + y − del teclado numérico |
  | F5 | 0x74 | 0x45420B, 0x45421F, 0x4542C6 | barra superior: alterna entre la información de la ciudad y la de los barcos (`FUN_004516d0`) |
  | F6 | 0x75 | 0x44B02E, 0x44B042, 0x44B2EF | panel de información de la flota (`[0x6F4040]`, `FUN_0049c620`) |
  | F7 | 0x76 | 0x44B06E, 0x44B082, 0x44B2A5 | correo (botón `obj+0x18C0`, `[0x6F4050]`, `FUN_004a39e0`) |
  | F8 | 0x77 | 0x454247, 0x45425B, 0x45429D | carta de navegación: `[0x6F34C0]` vfunc 0xCC/0x34 con 1, vista de la ciudad con 0. **No se puede cambiar**: M hace lo mismo, mejor |
  | F12 | 0x7B | 0x428A43, 0x428A61, 0x44B0EA, 0x44B0FE, 0x44B292 | mapa a pantalla completa, que activa el avance rápido (en la ventana, «Avance rápido») |
  | M (mod) | 0x4D | cueva: `mkey_open` / `mkey_close` | carta de navegación |

- **El cambio** (`KEY_SITES` y `CAVE_KEY_SITES` en `src/patcher.rs`): en cada instrucción se escribe la dirección `0x6E26B0 + VK` de la tecla nueva, o el VK en las de Pausa. 0x428A43 y 0x44B0EA son saltos a la cueva de la tecla M, y esa lectura de F12 está en la cueva (desplazamientos 0x2DD, 0x2EE y 0x2FA). Las de M están en 0x277, 0x281, 0x2E8 y 0x2F4.
- **En la ventana** (`SHORTCUTS`): cada atajo sale con lo que hace y su tecla original, por ejemplo «Abrir correo (F7)»; Pausa, solo «Pausa». En `--atajos` se nombran por la tecla original.
- **Teclas permitidas:** Pausa, F1–F7, F9, F11, F12 y las letras salvo la S. Quedan fuera las que ya hacen algo (números, Esc, Intro, Tab, flechas, + y −, F8, Ctrl+S…) y F10, que Windows trata como tecla de sistema. La herramienta no instala dos atajos con la misma tecla.
- **Reinstalar y restaurar:** `installed_keys` lee las teclas de un programa ya parcheado, para reinstalar con las mismas. `recover_original` vuelve a poner los bytes originales de todos los sitios. La autoprueba reinstala con Pausa → P y F12 → N y lo comprueba.
- **Sin probar en el juego.**

### 31.1 Sin atajos al escribir en un campo de texto

- **El problema.** Al pulsar una tecla, 0x415940 marca su byte en la tabla y después pasa la tecla a la pantalla. Los atajos leen el byte más tarde, en el bucle de fotogramas, sin mirar si se está escribiendo. Además, el manejador de teclas de la pantalla de juego (0x44B360) trata los números (grupos) y Pausa con el código de la tecla del mismo evento.
- **Cómo sabe el juego que se escribe.** El manejador base (0x40B220) pasa la tecla al elemento con el foco (`[obj+0xC4]`, vfunc 0x1C). Los dos tipos de campo de texto (vfunc en 0x41ED40 y 0x482F20) comprueban si se están editando (vfunc 0xC4) y convierten la tecla en carácter con `FUN_00415cb0` (`GetKeyboardState` + `ToAscii`). Nada más llama a esa función.
- **El cambio** (`asm/menu.S`, ahora 1039 bytes):
  - `typing` (entrada de `FUN_00415cb0`, `81 ec 04 01 00` → `jmp`): si la tecla es un espacio, una letra o un número, borra su byte de la tabla y la apunta en 0x71D7F0.
  - `pretype` (0x44B395, `call 0x40B220` → `call pretype`): borra esa nota antes de pasar la tecla al elemento con el foco.
  - `gamekey` (0x44B39A, `cmp esi,0x1B; jne` → `jmp`): si el campo de texto se quedó la tecla, salta al final del manejador (0x44B89F, como hace Esc); si no, sigue igual.
- La barra espaciadora cierra algunas ventanas, igual que Esc e Intro (0x426370, 0x434D50, 0x448B8F). Así no salta ningún atajo en una letra (M, o F5–F7 o F12 movidos a una letra, Pausa en una letra) ni la selección de grupos con los números, y un espacio escrito no cierra la ventana. Las teclas F, Pausa, Esc e Intro siguen funcionando igual mientras se escribe.
- **Sin probar en el juego**: probado con la autoprueba y la prueba de instalar y restaurar.

### 31.2 Las letras no chocan con teclas del juego (issue #26)

Comprobado en `Patrician3.exe` 1.13 sin modificar:

- **Tabla de teclas.** De las direcciones `0x6E26B0 + VK` de números y letras (VK 0x30–0x5A) solo se lee la de la S (0x6E2703, captura con Ctrl+S en 0x40D718). Por eso la S no se puede elegir.
- **Manejadores de teclas.** Todas las vfunc 0x1C (tecla pulsada) de las vtables del programa comparan el código de la tecla solo con: Tab, Intro, Pausa, Esc, los números 0–9, + y − del teclado numérico (0x44B360) y 0x0D (0x459BB0). Las de los campos de texto (0x41ED40, 0x482F20) comparan Retroceso, Esc, Espacio, flechas y Supr, y se quedan la tecla mientras se escribe (§31.1).
- **Resto del código.** Las demás comparaciones con 0x41–0x5A del código del juego (por debajo de 0x650000) son de texto: ajuste de líneas (0x4890D0), nombres y datos. Ninguna está en un manejador de teclas.
- **Tabla de atajos de Windows.** El programa solo trae la tabla estándar de MFC: Ctrl+C, Ctrl+V, Ctrl+X, Ctrl+Z, Mayús+Supr, Ctrl+Insert, Mayús+Insert, Alt+Retroceso, F6 y Mayús+F6. No hay ninguna letra suelta.
- La M de la carta de navegación es del mod (cueva) y los números se comparan en 0x44B3C5.

**Conclusión:** todas las letras salvo la S se pueden usar como atajo; `key_choices()` no cambia.

## 32. Ventana sin bordes

Issue #34.

- **El juego ya tiene un modo ventana.** La estructura de modo global (`0x6E2660`) tiene en `+0x20` el indicador de pantalla completa. Al arrancar, 0x48A09C lo pone a 1 (`mov [0x6E2680],esi`, con `esi = 1`) sin leerlo de ningún sitio: ni `P2.CFG`, ni el registro, ni la línea de órdenes. Con 0:
  - 0x48A0EE crea la ventana de 800 x 600 en lugar de 0 x 0 (`FUN_00415780`);
  - `FUN_004117a0` no quita el título ni el borde y, en los cambios de modo siguientes (0x411896), pone la ventana al tamaño pedido más el marco (`GetSystemMetrics` 7, 8 y 4), sin cambiar el modo de la pantalla;
  - el renderizador (`ddraw_dll.dll`) dibuja en el primario del escritorio y lleva sus copias al área cliente de la ventana (`ClientToScreen`, 0x50040D0, cuando el destino es el objeto de pantalla `0x500FD10`).
- **El cambio:**
  - `WINDOWED_PATCHES`: en 0x48A09C, `89 35` pasa a `89 1D` (`ebx`, que ahí vale 0).
  - La herramienta escribe 1 en `0x71D944` (`BORDERLESS_VA`). `winsize` (`asm/menu.S`) quita el título y el borde como hace el juego en pantalla completa (`GetWindowLongA`/`SetWindowLongA` con `style & 0xFF3BFFFF`, 0x4117CB) y centra la ventana (`SetWindowPos` con `SWP_NOZORDER | SWP_FRAMECHANGED`). `setmode` lo vuelve a hacer después de cada cambio de modo, porque `FUN_004117a0` le pone otra vez el marco, y la primera vez, que el juego no cambia el tamaño de la ventana.
- **Menú y pantalla de carga** (`present`): si el destino es el primario en ventana, apunta dónde está el área cliente (`ClientToScreen` con la ventana de `[pantalla+0x4C]`) y crea su superficie del tamaño de la pantalla (`GetSystemMetrics` 0 y 1). El renderizador deja el menú en esa superficie, en la posición de la ventana, y desde ahí se amplía a la ventana. Solo pinta de negro las bandas: pintar toda el área antes de ampliar parpadea en el primario.
- **Límite: no más grande que la pantalla.** El juego no se cuelga: su bucle sigue (0x40B760 → 0x40D110 → espera entre fotogramas, 0x411C9A, visto con winedbg), pero la copia del renderizador a una ventana que se sale de la pantalla falla en cada fotograma y la imagen se queda en la pantalla de carga. La herramienta solo deja elegir resoluciones que quepan (`display::fits_window`).
- **Descartado:**
  - una ventana normal, con título y borde: necesita margen, así que no admite la resolución de la pantalla;
  - reducir la imagen a una ventana más pequeña cuando la resolución no cabe: cargaba, pero daba muchos problemas en la partida.
- **Probado en el juego** (copia con Wine, niri, 1920 x 1080): sin bordes a 1920 x 1080 y a 1600 x 900, menú, pantalla de carga y partida. Sin probar en Windows.

## 33. Fotogramas por segundo en las Opciones del juego

**Qué ve la persona.** En Opciones, la fila «Profundidad de color» pasa a llamarse «Fotogramas por segundo». Con − y + se elige entre 30, 50, 60, 75, 90, 100, 120, 144, 165, 240 y «Sin límite». Por defecto es 50, como en el juego original. Se aplica al pulsar OK y se guarda en `P2.CFG` como el resto de opciones. El juego pasa a usar siempre 32 bits de color. En la herramienta no hay nada que elegir: la ventana solo explica dónde está la opción, y la instalación la incluye siempre.

### 33.1. Cómo limita el juego

`FUN_00411c60` se llama una vez por fotograma desde `FUN_0040d110`, en el bucle de 0x40B760. Código original:

```
411c60  mov ecx,[0x6e27dc] / inc ecx / mov [0x6e27dc],ecx   ; contador de fotogramas (no se usa para nada más)
411c75  call edi                    ; timeGetTime
411c77  mov esi,eax
411c79  mov eax,[0x6e27ec]
411c7e  sub esi,eax                 ; esi = ahora (sin el tiempo en pausa, 0x6E27EC)
411c80  mov eax,[0x6e27e0]          ; eax = fotograma anterior
411c85  mov ecx,esi                 ; 8b ce          <- aquí salta fpswait
411c87  sub ecx,eax                 ; 2b c8
411c89  cmp ecx,0x14                ; 83 f9 14       ¿han pasado 20 ms?
411c8c  jae 0x411ca6                ; 73 18
411c8e  sub eax,esi                 ; 2b c6
411c90  add eax,0x14                ; 83 c0 14       lo que falta hasta 20 ms
411c93  push eax
411c94  call [Sleep]
411c9a  call edi / sub eax,[0x6e27ec] / mov esi,eax / jmp 0x411cae
411ca6  push 1 / call [Sleep]       ; ya han pasado: descansa 1 ms
411cae  ...                         ; duración del fotograma -> 0x6E27E4; se suma al reloj 0x6E27E8
```

- El fotograma más corto es de 20 ms: el juego nunca pasa de 50 fotogramas por segundo.
- El movimiento (desplazamiento del mapa en 0x425520… y el resto) usa la duración del fotograma (`0x6E27E4`), no el número de fotogramas. Con más fotogramas el juego no va más rápido, solo más suave.
- El juego llama a `timeBeginPeriod(1)` en 0x48A01C, así que `Sleep` tiene precisión de 1 ms y las esperas cortas se cumplen.

### 33.2. La fila de Opciones que se reutiliza

Una fila nueva habría exigido botones y campos que el objeto de Opciones no tiene, así que se aprovecha la de «Profundidad de color», justo debajo de la resolución.

- **Índice:** `[opciones + 0x164]`, donde `[0x6F34D8]` es la pantalla de Opciones (0x2C98 bytes, se crea en 0x455B97 con el constructor `FUN_00483670`). Se guarda como `FARBTIEFE` en `P2.CFG` (se lee en 0x483AE4 y se escribe en 0x484E55, apartado 16). Antes valía 0 (16 bits) o 1 (32 bits); ahora es el índice de la tabla de abajo.
- **Botones:** el objeto de modos (`ecx` en `FUN_00429760`) guarda la resolución en `+4` y la profundidad en `+8`. Sus botones están en `+0xC` (resolución −), `+0x10` (resolución +), `+0x14` (fila −) y `+0x18` (fila +). Se encienden o apagan con la función virtual `+0x34`.
- **+ y − originales:** `FUN_00429920` (+) y `FUN_00429960` (−) solo aceptaban 0 y 1, y antes de cambiar miraban en el registro si el modo de 16 o 32 bits estaba disponible. Por eso se sustituyen.

### 33.3. Tabla de tasas

Los índices se guardan en este orden. El 0 sigue siendo 50 (el valor por defecto de `FARBTIEFE` y el del juego). El 30 va el último para no guardar números negativos, porque no está claro que `GetPrivateProfileIntA` los lea bien. En pantalla, + y − recorren el orden de menor a mayor (`FPS_SHOWN`): 30, 50, 60 … 240, Sin límite.

| Índice | Texto | ms (`0x71CE40 + i`) | Límite real (1000 / ms) |
|---|---|---|---|
| 0 | 50 | 20 | 50 |
| 1 | 60 | 16 | 62,5 |
| 2 | 75 | 13 | 76,9 |
| 3 | 90 | 11 | 90,9 |
| 4 | 100 | 10 | 100 |
| 5 | 120 | 8 | 125 |
| 6 | 144 | 7 | 142,9 |
| 7 | 165 | 6 | 166,7 |
| 8 | 240 | 4 | 250 |
| 9 | Sin límite | 0 | sin límite (queda el descanso de 1 ms por fotograma) |
| 10 | 30 | 33 | 30,3 |

Como los ms son enteros, algunas tasas salen aproximadas. Para que la tasa nunca quede por debajo de la elegida se redondea hacia abajo (60 → 16 ms, no 17), salvo en 144, que se queda en 7 ms (142,9).

Un `FARBTIEFE=1` de antes (32 bits) pasa a ser 60 FPS. Un valor fuera de 0..10 lo acota `setdepth` en Opciones, y `fpswait` lo trata como 50.

### 33.4. Datos nuevos

En la zona libre del final de `.rsrc` (apartado 8), entre los textos del menú de resoluciones (que acaban en 0x71CD80) y el código de `asm/menu.S` (0x71D000). La instalación comprueba que todo el hueco 0x71C840–0x71D000 está a cero antes de escribir.

| VA | Archivo | Contenido | En `src/patcher.rs` |
|---|---|---|---|
| 0x71CD80 | 0x2D3D80 | 11 punteros `0x71CDB0 + i*12` | `FPSPTR_VA` |
| 0x71CDB0 | 0x2D3DB0 | 11 textos de 12 bytes, rellenos con ceros, en Latin-1 («Sin l\xEDmite») | `FPSSTR_VA`, `fps_table()` |
| 0x71CE40 | 0x2D3E40 | 11 bytes: ms por índice | `FPSMS_VA` |

`FPS_CHOICES` tiene los pares (ms, texto) en el orden guardado; de ahí salen las tres tablas.

### 33.5. Código nuevo (`asm/menu.S`)

Desplazamientos desde 0x71D000:

| Rutina | Desplazamiento | VA | Entra desde |
|---|---|---|---|
| `fpswait` | 0x643 | 0x71D643 | `jmp` en 0x411C85 |
| `dnext` | 0x67F | 0x71D67F | `jmp` en 0x429920 (+) |
| `dprev` | 0x69A | 0x71D69A | `jmp` en 0x429960 (−) |
| `arrows2` | 0x6B7 | 0x71D6B7 | `jmp` desde `arrows` (`asm/cave.S`) |

- **`fpswait`** sustituye a las instrucciones de 0x411C85 a 0x411C93 (`eax` = fotograma anterior, `esi` = ahora):
  1. `edx = [0x6F34D8]`. Si es nulo (aún no existe la pantalla de Opciones) o el índice `[edx+0x164]` es mayor que 10, usa 20 ms.
  2. Si no, `edx = byte [0x71CE40 + índice]`.
  3. Si `ahora − anterior >= edx`, vuelve a 0x411CA6 (`Sleep(1)`). Si no, empuja `anterior − ahora + edx` y vuelve a 0x411C94 (`call [Sleep]`).
  
  Con 0 ms, la comparación siempre se cumple y queda solo el `Sleep(1)`. El resto de la función (duración del fotograma, reloj) no cambia.
- **`dnext`** (+): de 30 (índice 10) pasa a 50 (índice 0); en «Sin límite» (9) se queda; en el resto, índice + 1. Después llama a `setdepth`.
- **`dprev`** (−): de 50 (0) pasa a 30 (10); en 30 se queda; en el resto, índice − 1. Después llama a `setdepth`.
- **`arrows2`**: hace lo mismo que el antiguo `arrows` (`FUN_00429760`) para la resolución, pero en la fila de FPS apaga − en 30 y + en «Sin límite».

En `asm/cave.S`:

- **`setdepth`** (0x71C8D7) acota el índice a 0..10 (antes, 0..1), lo guarda en `[ecx+8]` y llama a `arrows`.
- **`arrows`** (0x71C8FB) queda en un `jmp 0x71D6B7` (`arrows2`) y el resto se rellena con `nop` hasta `resize` (`.org 0xd3`), para que no se mueva ninguna etiqueta de la cueva ni sus desplazamientos en `HOOKS`.

### 33.6. Parches en el código del juego

Los tres saltos (`MENU_HOOKS`, `jmp` de 5 bytes):

| VA | Original | Qué hacía |
|---|---|---|
| 0x411C85 | `8b ce 2b c8 83` | `mov ecx,esi; sub ecx,eax; cmp…` (espera de 20 ms) |
| 0x429920 | `8b 41 08 53 56` | inicio de `FUN_00429920` (+ de profundidad) |
| 0x429960 | `8b 41 08 53 56` | inicio de `FUN_00429960` (− de profundidad) |

El texto y los valores de la fila, y «siempre 32 bits» (`DEPTH_PATCHES`):

| VA | Original | Nuevo | Efecto |
|---|---|---|---|
| 0x485AB6 | `8b 14 8d 30 02 6a 00` | `8b 14 8d 80 cd 71 00` | `mov edx,[ecx*4+0x6A0230]` («16 bits», «32 bits») pasa a leer `[ecx*4+0x71CD80]` |
| 0x6A00E8 | «Profundidad de color» + 3 ceros | «Fotogramas por segundo» + 1 cero | título de la fila (23 bytes, el mismo hueco) |
| 0x44A7B3 | `84 c9` (`test cl,cl`) | `eb 0d` | configuración guardada: salta a `mov [esp+0x54],0x20` |
| 0x453D9E | `3b fb` (`cmp edi,ebx`) | `eb 11` | al empezar o cargar partida: salta a `mov [esp+0x20],0x20` |
| 0x4599C1 | `10` | `20` | `mov [esp+0x44],0x10` pasa a 0x20; el índice ya no lo cambia |
| 0x486A28 | `85 f6` (`test esi,esi`) | `eb 11` | OK en Opciones: salta a `mov [esp+0x50],0x20` |
| 0x48AA43 | `3b f3` (`cmp esi,ebx`) | `eb 11` | salta a `mov [esp+0x2c],0x20` |

En los cinco sitios el juego convertía el índice en 16 o 32 bits por píxel antes de cambiar el modo de pantalla; ahora siempre pone 32. Los menús siguen a 16 bits, como antes.

`foff` (VA → posición en el archivo) admite ahora `.rdata` y `.data`, porque el título está en `.data` (0x6A00E8 → 0x2A00E8). `.data` solo está en el archivo hasta 0x6CD000 (`DATA_FILE_END_VA`); de 0x6CD000 a 0x716000 es memoria sin datos en el archivo, y para ese tramo `foff` devuelve `None` (antes daba una posición dentro de `.rsrc`; issue #41). Los límites son constantes con nombre (`TEXT_VA`, `DATA_VA`, `DATA_RAW_SIZE`, `RSRC_RAW_SIZE`…). La prueba `section_layout_matches_the_program` los compara con las cabeceras de sección de `originales/Patrician3.exe`, y `file_offsets` comprueba que el tramo sin datos da `None` y que todas las direcciones que se parchean están en el archivo.

### 33.7. Instalación, comprobación y restauración

- **`patch_exe`** comprueba que los 3 saltos y los 7 `DEPTH_PATCHES` tienen los bytes originales (si no, «No reconozco este Patrician3.exe…»). Después los escribe junto con las tres tablas. No depende de `Extras`: va siempre.
- **`verify_exe`** exige los bytes nuevos de `DEPTH_PATCHES` y los textos. **`fps_in_options`** comprueba además los ms; lo usan las pruebas y la autoprueba («FPS en Opciones: true»).
- **Restaurar con copia de seguridad** devuelve el exe original entero.
- **Sin copia** (`recover_original`): `UNPATCH_REGIONS` incluye los 10 sitios de arriba, y además 0x411C8B y 0x411C92, de la primera versión de esta función (ver abajo), para poder reconstruir también un programa parcheado con ella. El resultado tiene que coincidir con `SHA_113_FX`.
- **Pruebas:** `patch_and_recover_round_trip` (con el exe de `originales/`) y `frame_rate_table`. Esta última comprueba que los textos caben en 12 bytes, que 50 es el índice 0, que las tablas no se solapan con el código de 0x71D000, que el orden en pantalla es creciente y que el título nuevo ocupa lo mismo que el antiguo.

### 33.8. Versiones anteriores (no publicadas)

1. La herramienta cambiaba los dos bytes `0x14` de 0x411C8B (`cmp`) y 0x411C92 (`add`) por el fotograma más corto (`--fps`, y una fila en «Pantalla»). Con solo el primero no bastaba: el juego seguía durmiendo hasta los 20 ms y se quedaba en 50 (lo vio la persona con `GALLIUM_HUD=fps`).
2. Se añadió un número a elegir (10–1000), limitado a 127 ms porque los dos `imm8` tienen signo.
3. Se pasó la elección al juego, primero con 5 tasas y luego con las 11 de ahora. Se quitaron `--fps` y `Extras.frame_ms`.

### 33.9. Probado

- La persona lo probó en el juego con 5 tasas. Con las 11, sin probar todavía.
- Autoprueba y pruebas unitarias: bien.
- Sin probar en Windows.

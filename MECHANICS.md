# Cómo funciona el menú de resoluciones (y qué cambia el mod)

Leído del Patrician3.exe 1.13 FX (SHA-256 124ea87f04fe…8b40) con Ghidra (native_function_pseudocode) y objdump. Direcciones = memoria; "archivo" = posición en el fichero (memoria − 0x400000).

## 1. El menú de Opciones — FUN_004854d0
- Dibuja el menú «Opciones»; la casilla de resolución muestra `PTR_s_800_x_600[obj+0x168]` (tabla en 0x6a0278, leída en 0x485a79) y la profundidad `PTR_s_16_bits[obj+0x164]` (0x6a0230).
- Textos: archivo 0x2a01b8 «800 x 600», 0x2a01c4 «1024 x 768», 0x2a01d0 «1280 x 1024»; 12 bytes cada uno (máx. 11 letras). **El mod reescribe los dos últimos.**

## 2. Qué casillas se pueden elegir — FUN_004299c0, FUN_00429540, FUN_004298d0/00429880
- FUN_004299c0 abre `HKLM\SOFTWARE\Ascaron\Patrizier 2` (RegCreateKeyExA) y, para cada texto «800x600x16\t%s»… (0x698604, 6 entradas), saca «%dx%dx%d» y lee ese valor. Dato `UNTESTED`=0, `OK`=1, `INAVAILABLE`=2 → tabla obj+0x1c (3 resoluciones × 2 profundidades).
- FUN_00429540(índice): acota a 0..2 y solo acepta la casilla si su estado es 1 (OK); si no, busca la primera que esté OK. FUN_004298d0/00429880 (flechas del menú) saltan las que no estén OK.
- **Regla para el mod:** los nombres del registro no cambian («1024x768x16»…), así que las casillas nuevas heredan el estado guardado. El mod incluye `activar_resoluciones.reg` que pone las seis en `OK` (también en WOW6432Node, que es donde mira un programa de 32 bits en Windows de 64 bits o en Wine).

## 3. De casilla a resolución — 5 sitios
`mov [esp+X], ancho ; mov [esp+Y], alto` según obj+0x168: 0 → 800×600, 1 → 0x400×0x300, 2 → 0x500×0x400.
- FUN_00453a70 (empezar/cargar partida; sitio 0x453d71): primero pone 800×600×16; si el indicador obj+0x2639 está activo aplica la casilla del menú (+0x168) y la profundidad (+0x164 → 16 o 32 bits). **Por eso la resolución se aplica al empezar o cargar partida.**
- 0x44a78a, 0x4599a8 (leen la configuración guardada en [0x6f3ad0]+0x1f/+0x20), 0x486a02 (al aceptar Opciones), 0x48aa16.
- Si el cambio de modo falla (FUN_004117a0 devuelve 0), 0x486a02 pone obj+0x168 = 0 y +0x164 = 0 y 0x44a78a borra la configuración: **el juego vuelve a 800 x 600**.
- El mod cambia los cinco sitios de cada casilla sustituida (el script del repositorio se saltaba 0x44a78a).

## 4. Aplicar el modo — FUN_004117a0
Crea o cambia la pantalla (FUN_0040fed0 / FUN_00410520), ajusta la ventana y guarda **ancho en 0x6e27d0 y alto en 0x6e27d4**; limita el ratón a ese tamaño. No comprueba una lista de tamaños: cualquier tamaño que acepte la tarjeta gráfica vale.

## 5. Diseño de pantalla según el ancho
- **FUN_00450620**: `if ancho == 800` → diseño 800 (objeto +0x8e0, sección 0 de accelMap); `else if ancho == 0x400` → diseño 1024 (+0x9b8 barra, +0xd18 panel, sección 1); `else if ancho == 0x500` → diseño 1280 (+0xa90, +0xdf0, sección 2); **si no coincide ninguno, se salta el diseño entero**. Comprobaciones en 0x4506a5 / 0x4506b0 / 0x4506bb.
- **FUN_00450bc0**: el mismo triple `if` (0x450bc8 / 0x450bd5 / 0x450bdc) elige el ancho de barra; los botones de abajo se reparten en ancho/6. En 0x450dd0: margen 0 si ancho = 800, `((ancho != 0x400) ? -16 : 0) + 30` → 30 px diseño 1024, 14 px diseño 1280 (`sub eax,0x400` en 0x450ddb).
- **FUN_00428260** (0x428381): `if ancho == 0x500` usa el gráfico 0x7545 (variante 3), si no 0x7555 (variante 1).
- **Regla para el mod:** en todas esas comprobaciones el mod pone el ancho nuevo de su casilla (0x400 → ancho de la casilla 2; 0x500 → ancho de la casilla 3). Por eso los dos anchos deben ser distintos entre sí y distintos de 800 (que se comprueba primero).

## 6. Piezas del marco — FUN_0044b910 + screenGame.ini
FUN_0044b910 carga por nombre: ObenLinks800Anim=ANIM1, **ObenLinks1024Anim=ANIM41, ObenLinks1280Anim=ANIM42** (barra superior), **RechtsUnten1024Anim=ANIM43, RechtsUnten1280Anim=ANIM44** (panel de abajo a la derecha), además de ObenRechts, VertikalRechtsBalken y HorizontalRechtsBalken (comunes).

## 7. Archivos que cambia el mod (por casilla)
Barra superior = (ancho − 284) × 42; panel = 284 × (alto − 600) en (ancho − 284, 600); mapa completo = ancho × alto. Coincide línea por línea con el paquete 1920x1080 del repositorio para el diseño 1280.
- accelMap.ini: [SCREEN1]/[SCREEN2] Size, [ANIM1]/[ANIM2] Frame0 (texturas 30023/30024).
- textures.ini: [TEX8]/[TEX9] panel, [TEX10]/[TEX11] barra, [TEX30023]/[TEX30024] mapa.
- screenGame.ini: [ANIM41]/[ANIM42] barra, [ANIM43]/[ANIM44] panel (Frame0 y Pos).
- BMP de 8 bits con su paleta: mapa estirado (vecino más cercano), barra con 20 px de cada extremo intactos y el centro repetido, panel estirado. Las del diseño 1024 se hacen a partir de las de 1280 (mismo dibujo).

## 9. Menú ampliado (lo que hace ahora el mod) — probado en el juego
**Clave que lo permite:** el tamaño de cada pieza del marco no es fijo. GetSize (0x402340) lo calcula a partir de los rectángulos de su animación, que están en memoria: `obj+0xa0 → [fotograma 0] → {x, y, ancho, alto}` (16 bytes; ancho en +8, alto en +0xc). La posición se guarda con vfunc 0x78 (0x402110 → 0x4020f0, campo +0x20).

Código nuevo en el hueco de ceros al final de `.rsrc`: archivo 0x2d3840–0x2d4000, VA 0x71c840–0x71d000. La sección pasa a tener VirtualSize 0x7000 y permiso de ejecución. Fuente en `asm/cave.S`, 316 bytes en 0x71c880:
- **select** (+0x00, sustituye FUN_00429540): acota el índice a 0..N−1, sin depender del registro.
- **next/prev** (+0x27/+0x32, sustituyen FUN_00429880/FUN_004298d0): botones + y −.
- **available** (+0x3d, sustituye FUN_004296d0) y **setdepth** (+0x57, sustituye FUN_004295f0): profundidad 0..1.
- **arrows** (+0x7b, sustituye FUN_00429760): enciende o apaga los botones −/+ de resolución (+0xc/+0x10) y de profundidad (+0x14/+0x18) con vfunc 0x34.
- **resize** (+0xd3): se entra desde 0x4506c6, la rama del diseño grande de FUN_00450620. Pone el ancho de la barra (obj+0xa90) a ancho−284 y el alto del panel (obj+0xdf0) a alto−600, coloca el panel en (ancho−284, 600) con vfunc 0x78 y vuelve a 0x4506cc.

Datos: N en 0x71cbfc, tabla {ancho, alto} en 0x71cc00, punteros a textos en 0x71cc80 y textos (12 bytes) en 0x71ccc0. Máximo 16 entradas.

Otros cambios en el programa:
- Los 5 sitios de casilla→tamaño (0x44a76d, 0x453d56, 0x45997b, 0x4869e7, 0x48a9fb) se reescriben en su sitio: `cmp idx,[N]; jae fin; push [idx*8+tabla]; pop [esp+X]; push [idx*8+tabla+4]; pop [esp+Y]`.
- 0x485a7c: el menú lee los textos de la tabla nueva.
- Diseño: cualquier ancho distinto de 800 usa el diseño grande. En 0x4506b0 y 0x450bd5, `cmp 0x400` pasa a `cmp −1`; se anulan los saltos de 0x4506c0 y 0x450be1; en 0x450ddb, `sub 0x400` pasa a `sub −1` (margen de 14 px); en 0x42838b, el salto pasa a ser siempre el del gráfico 0x7545.
- Archivos: el diseño grande ([TEX9]/[TEX11]/[TEX30024], [ANIM42]/[ANIM44], [SCREEN2]/[ANIM2]) se prepara para la resolución mayor de la lista; el código recorta la barra y el panel al tamaño real.
- La entrada 0 sigue siendo 800 x 600 (diseño propio del juego).

Probado en la copia del juego instalado: el menú muestra las 9 entradas, y las partidas se ven bien a 1600x900, 2560x1440 y 1280x720 (capturas en pruebas/). Sin comprobar: el mapa completo (sección 2 de accelMap) en resoluciones menores que la mayor.

## 10. Mapa a pantalla completa — probado en el juego
- accelMap.ini (que `FUN_00450620` vuelve a leer en cada cambio de modo, con la sección en `push 2` de 0x450757): `Size` escala la posición de ciudades y clics; el fotograma `[ANIMk]` dibuja la textura sin escalarla (la recorta).
- Regla: imagen = fotograma = Size = resolución real.
- Código nuevo `mapsec` (0x71C9BC, desvío en 0x450757): carga `[SCREEN(3+i)]` para la entrada `i` cuyo ancho y alto coinciden con los actuales; si no hay ninguna, la sección 2.
- Archivos: `[SCREEN(3+i)]/[ANIM(3+i)]` en accelMap.ini, `[TEX(30100+i)]` en textures.ini, los IDs añadidos a `scrollmaps.ini [TEXLIST30000]` y `images/Vollansichtskarte_WxH.bmp` (el original 2400x1800 estirado).
- Detalle completo en DOCUMENTACION_TECNICA.md, apartado 23.

## 8. Por qué antes no cabían más de tres casillas (superado por el apartado 9)
- Las piezas del marco son elementos de interfaz (vtable 0x66b658, constructor 0x401060). Posición: vfunc 0x64 (0x402070) escribe +0x14/+0x18. Tamaño: vfunc 0x44/0x48 (0x401f70/0x401f90) → GetSize 0x402340, que lo calcula **a partir de los fotogramas de su animación** (+0x94, +0xa4, +0xa8), es decir, del `Frame0` de screenGame.ini. No hay forma de fijar el ancho de la barra mientras se juega.
- FUN_00450620 coloca la columna derecha (+0x808, +0xc40, +0xb68) en `ancho de la barra` y FUN_00450bc0 reparte los botones en `ancho de la barra / 6`.
- Solo existen tres juegos de marcos (ANIM1 / ANIM41+43 / ANIM42+44) y se eligen por ancho exacto. Tres anchos distintos como máximo, y uno es el 800 (sin panel inferior).
- Además, el menú acota el índice a 0..2 en FUN_00429540, FUN_004298d0, FUN_00429880, FUN_004296d0 y FUN_00429760, la tabla de disponibilidad tiene 6 casillas en obj+0x1c (seguida de otros datos en +0x34) y la tabla de textos 0x6a0278 va seguida de otro puntero (0x6a0284) que usa el menú.
- Conclusión: una cuarta resolución con otro ancho exige código nuevo que redimensione los marcos mientras se juega. Sin poder ejecutar el juego aquí no se puede hacer con garantías.

## Valores
| Valor | Dato | Fuente |
|---|---|---|
| casillas del menú | 3 | FUN_00429540 (acota 0..2) |
| profundidades | 16 / 32 bits | FUN_00453a70 (+0x164 → 0x10 / 0x20) |
| casilla 2 | 2560 x 1440 | elección por defecto (estimado) |
| casilla 3 | 1920 x 1080 | elección por defecto (estimado) |
| estado necesario en el registro | OK (=1) | FUN_00429540 / FUN_004299c0 |
| resolución al fallar | 800 x 600 | 0x486a02 |
| resolución antes de aplicar la del menú | 800 x 600 x 16 | FUN_00453a70 |
| ancho actual | global 0x6e27d0 | FUN_004117a0 |
| alto actual | global 0x6e27d4 | FUN_004117a0 |
| margen botones diseño 1024 / 1280 | 30 / 14 px | FUN_00450bc0 (0x450dd0) |
| reparto de botones inferiores | ancho de barra / 6 | FUN_00450bc0 |
| ancho columna derecha | 284 | screenGame.ini [ANIM44] (996 + 284 = 1280) |
| fila de inicio del panel | 600 | screenGame.ini [ANIM44] Pos |
| alto barra superior | 42 | textures.ini [TEX11] |
| extremo de barra conservado | 20 px | estimado a la vista |
| resolución mínima | 1024 x 720 | estimado (alto − 600 debe quedar positivo) |

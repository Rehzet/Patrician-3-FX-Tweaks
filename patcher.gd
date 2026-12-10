class_name P3Patcher
extends RefCounted
## Extends the game's own options menu (Patrician III 1.13, FX Spanish) from three
## resolution entries to a list of up to 16. Every offset, pattern and rule here is
## documented in MECHANICS.md; the new machine code is in asm/cave.S.

const SHA_113_FX := "124ea87f04fe6067e4af3767ed88957d14002994590253a8e093fdf1bb4b8b40"

const MIN_W := 1024
const MIN_H := 720
const MAX_W := 3840
const MAX_H := 2160
const MAX_ENTRIES := 16
const LABEL_ROOM := 12
const SIDE_PANEL_W := 284   # right-hand column
const TOP_ROWS := 600       # the lower-right panel starts 600 px down
const BAR_H := 42           # top bar height
const BAR_CAP := 20         # ornament kept at each end when the top bar is widened

## The first entry stays 800 x 600: the game picks its own small layout for width 800.
const DEFAULT_ENTRIES := [
	{"w": 800, "h": 600}, {"w": 1024, "h": 768}, {"w": 1280, "h": 720}, {"w": 1366, "h": 768},
	{"w": 1600, "h": 900}, {"w": 1920, "h": 1080}, {"w": 1920, "h": 1200}, {"w": 2560, "h": 1080},
	{"w": 2560, "h": 1440},
]

# ---------------------------------------------------------------- new data area
## The tail of .rsrc (file 0x2d3840-0x2d4000, VA 0x71c840-0x71d000) is zero padding
## inside the loaded image. The mod marks .rsrc executable and puts its code and
## tables there.
const RSRC_VA := 0x716000
const RSRC_RAW := 0x2cd000
const CAVE_VA := 0x71c880
const N_VA := 0x71cbfc       # number of entries
const TBL_VA := 0x71cc00     # {width, height} x 16
const LBLPTR_VA := 0x71cc80  # pointer to each menu text x 16
const LBLSTR_VA := 0x71ccc0  # menu texts, 12 bytes each

## asm/cave.S assembled at 0x71c880 (772 bytes): select +0x00, next +0x27, prev +0x32,
## available +0x3d, setdepth +0x57, arrows +0x7b, resize +0xd3, mapsec +0x13c, scaleset +0x1a4, chartsize +0x243, mkey_open +0x276, mkey_close +0x2e7 (navclamp +0x178 is kept but not used).
const CAVE_HEX := "8b44240485c07d0231c08b15fccb710039d07c038d42ff89410451e85b000000598b4104c204008b41044050e8cfffffffc38b41044850e8c4ffffffc38b44240485c07c0d3b05fccb71007d05b001c2040031c0c204008b44240485c07d0231c083f8017e05b80100000089410851e807000000598b4108c2040053565789ce31db8b460485c07e0383cb018b15fccb71004a39d07d0383cb028b460885c07e0383cb0483f8017d0383cb0831ff8b4cbe0c85c9741389d889fa5189d1d3e85983e001508b01ff50344783ff047cdf5f5e5bc3608b3dd0276e0081ef1c0100008b1dd4276e0081eb580200008d8e900a00008b81a000000085c074098b0085c074038978088d8ef00d00008b81a000000085c074098b0085c0740389580c8d8ef00d00006858020000578b01ff5078618b86900a000068cc064500c3a1d0276e008b15d4276e0031c93b0dfccb710073153b04cd00cc710075093b14cd04cc7100740841ebe3b9ffffffff8d4103505189e1685c074500c38b7e3081ff080700007e08bf08070000897e308b562c81fa600900007e08ba6009000089562c68b2174700c331c089814c020000898160020000db412cdc35d0d46600db4130dc35c8d46600dbf17204ddd8eb02ddd9dd9168020000dd9170020000d9c0dc0dd0d46600dd1de0cb7100db412cdc25e0cb7100dc0dd8d46600d9c0dc05d8d46600dd1dc0cb7100d8f1dd1dd0cb7100d9c0dc0dc8d46600dd1de0cb7100db4130dc25e0cb7100dc0dd8d46600d9c0dc05d8d46600dd1dc8cb7100d8f1dd1dd8cb7100ddd8c3ff742408ff742408e8b03acfff83c4088b4c24088139600900007e06c70160090000817904080700007e07c7410408070000c3a0fd266e0084c0745dc605fd266e0000608b0dc0346f0085c9744ae86a9dceff84c00f94c30fb6db8b0dc0346f00538b01ff90cc0000008b0dc0346f00538b01ff503483f3018b0d2c88700085c97415538b01ff90cc0000008b0d2c887000538b01ff503461a02b276e0068efb04400c3a0fd266e0008052b276e00c605fd266e0000a02b276e0068488a4200c3"

## Old functions of the menu's mode object, replaced by a jump to the new code.
const HOOKS := [
	{"va": 0x429540, "to": 0x00, "orig": "8b4424045356", "what": "elegir resolución (FUN_00429540)"},
	{"va": 0x429880, "to": 0x27, "orig": "8b410456be01", "what": "botón + (FUN_00429880)"},
	{"va": 0x4298d0, "to": 0x32, "orig": "8b410456be01", "what": "botón − (FUN_004298d0)"},
	{"va": 0x4296d0, "to": 0x3d, "orig": "8b44240485c0", "what": "¿disponible? (FUN_004296d0)"},
	{"va": 0x4295f0, "to": 0x57, "orig": "8b44240453bb", "what": "profundidad de color (FUN_004295f0)"},
	{"va": 0x429760, "to": 0x7b, "orig": "83ec188b4108", "what": "activar botones (FUN_00429760)"},
	{"va": 0x450757, "to": 0x13c, "orig": "6a02518bcc", "what": "mapa a pantalla completa: sección de accelMap.ini propia de cada resolución (FUN_00450620)"},
	{"va": 0x428210, "to": 0x1a4, "orig": "83ec08db41", "what": "mapa a pantalla completa: escala uniforme y centrado (FUN_00428210)"},
]

## The five places that turn the menu index into width/height now read the table.
## Each block is rewritten in place (same length, NOP padded).
const SITES := [
	{"va": 0x44a76d, "orig": "8a411f84c075", "hex": "0fb6411f3b05fccb71007316ff34c500cc71008f44244cff34c504cc71008f442450909090909090909090909090909090909090909090909090909090909090909090"},
	{"va": 0x453d56, "orig": "3bf37512", "hex": "3b35fccb71007316ff34f500cc71008f442418ff34f504cc71008f44241c909090909090909090909090909090909090909090909090909090909090909090909090"},
	{"va": 0x45997b, "orig": "8a411f487427", "hex": "0fb6411f3b05fccb71007316ff34c500cc71008f44243cff34c504cc71008f442440909090909090909090909090909090909090909090909090909090"},
	{"va": 0x4869e7, "orig": "85c07512", "hex": "3b05fccb71007316ff34c500cc71008f442448ff34c504cc71008f44244c9090909090909090909090909090909090909090909090909090909090909090909090"},
	{"va": 0x48a9fb, "orig": "3bc37512", "hex": "3b05fccb71007316ff34c500cc71008f442424ff34c504cc71008f442428909090909090909090909090909090909090909090909090909090909090909090909090"},
]

## Every width other than 800 takes the large (1280) layout, which the new code
## fits to the real size.
const SMALL_PATCHES := [
	{"va": 0x4506b0, "orig": "3d00040000", "new": "3dffffffff", "what": "FUN_00450620: sin diseño 1024"},
	{"va": 0x4506c0, "orig": "0f85ff010000", "new": "909090909090", "what": "FUN_00450620: diseño grande para cualquier ancho"},
	{"va": 0x450bd5, "orig": "3d00040000", "new": "3dffffffff", "what": "FUN_00450bc0: sin diseño 1024"},
	{"va": 0x450be1, "orig": "7545", "new": "9090", "what": "FUN_00450bc0: diseño grande para cualquier ancho"},
	{"va": 0x450ddb, "orig": "2d00040000", "new": "2dffffffff", "what": "FUN_00450bc0: margen de 14 px"},
	{"va": 0x42838b, "orig": "7411", "new": "eb11", "what": "FUN_00428260: gráfico del diseño grande"},
	{"va": 0x485a7c, "orig": "78026a00", "new": "80cc7100", "what": "FUN_004854d0: tabla de textos nueva"},
	# sea chart: its two scroll limits read the background size through chartsize
	# (0x71cac3), which caps it at the map's 2400 x 1800 even when the texture carries
	# a black margin for wide screens
	{"va": 0x4751f8, "orig": "e883b3f9ff", "new": "e8c6782a00", "what": "carta de navegación: límite de desplazamiento (FUN_00475xxx)"},
	{"va": 0x4760e7, "orig": "e894a4f9ff", "new": "e8d7692a00", "what": "carta de navegación: límite al centrar (0x4760a0)"},
	# M key: in the game screen it toggles the interactive sea chart (as clicking the sea
	# minimap does); in the full-screen map it closes it like F12 (mkey_close)
	{"va": 0x44b0ea, "orig": "a02b276e00", "new": "e9071a2d00", "what": "tecla M abre o cierra la carta de navegación (como el minimapa, 0x493d77)"},
	{"va": 0x428a43, "orig": "a02b276e00", "new": "e91f412f00", "what": "tecla M cierra el mapa a pantalla completa (como F12)"},
	# full-screen map: the three places that turn world coordinates into screen ones
	# now add the centring offsets that scaleset stores (0x71cbc0..0x71cbd8)
	{"va": 0x428db0, "orig": "dc05d8d46600", "new": "dc05c0cb7100", "what": "FUN_00428260: x + desplazamiento (barcos)"},
	{"va": 0x428de4, "orig": "dc05d8d46600", "new": "dc05c8cb7100", "what": "FUN_00428260: y + desplazamiento (barcos)"},
	{"va": 0x428e24, "orig": "dc05d8d46600", "new": "dc05c0cb7100", "what": "FUN_00428260: x + desplazamiento (marcas)"},
	{"va": 0x428e59, "orig": "dc05d8d46600", "new": "dc05c8cb7100", "what": "FUN_00428260: y + desplazamiento (marcas)"},
	{"va": 0x4284e6, "orig": "dd5c2434dd442434", "new": "dc05d8cb71009090", "what": "FUN_00428260: y + desplazamiento (ciudades)"},
	{"va": 0x428500, "orig": "dd5c2438dd442438", "new": "dc05d0cb71009090", "what": "FUN_00428260: x + desplazamiento (ciudades)"},
]
## Main menu at the chosen resolution (asm/menu.S, assembled at 0x71d000 in the 0x1000
## bytes the mod adds to the end of .rsrc): setmode +0x0 (entry of FUN_004117a0),
## present +0x1ae (the offscreen -> back buffer copy at 0x40d6e1), mouse +0x328
## (OnMouseMove, 0x415a90). Data: DDBLTFX at 0x71d800, our surface at 0x71d900,
## DDSURFACEDESC at 0x71d980.
const MENU_VA := 0x71d000
const MENU_HEX := "c705c0d8710000000000a100d9710085c07410508b08ff5108c70500d97100000000008b442408817808200300000f855e01000081780c580200000f85510100006830d469006a00683cd469006848d46900ff15acb2660085c00f8e320100008b0dfccb710039c87c038d41ff8b0cc500cc71008b14c504cc710081f9200300000f8e0b010000890df8d871008915fcd8710056578b7424108935f4d87100bf70d87100b912000000f3a55f5e8b0df8d87100890d78d871008b0dfcd87100890d7cd871006870d87100ff742408e8d000000083c40885c07513ff35f4d87100ff742408e8ba00000083c408c35053a1f8d87100c1e01031d2bb20030000f7f389c1a1fcd87100c1e01031d2bb58020000f7f339c87e0289c889c1b820030000f7e1c1e810a3ccd87100b858020000f7e1c1e810a3d0d87100a1f8d871002b05ccd87100d1e8a3c4d87100a1fcd871002b05d0d87100d1e8a3c8d87100c705d0276e0020030000c705d4276e0058020000c70540e66d0090010000c70538e66d002c010000c705c0d87100010000005b58c3ff742408ff742408e80400000083c408c3a1b0276e0068a5174100c3833dc0d87100000f8468010000608b1df8e46c0081eb80f300008bbb84e9060085ff0f844c010000837f04040f85420100008d8310fd0000ffd039f80f84320100008b6f4885ed0f84270100008b3500d9710085f6741a568b06ff506085c07457568b06ff5008c70500d97100000000008bb32092060085f60f84f5000000a1fcd87100a388d97100a1f8d87100a38cd971006a006800d971006880d97100568b06ff501885c0740fc70500d9710000000000e9bc000000a100d97100894748ff742424e8c927cfff83c404896f48c705e4d8710000000000c705e8d8710000000000c705ecd8710020030000c705f0d8710058020000a1c4d87100a3d4d871000305ccd87100a3dcd87100a1c8d87100a3d8d871000305d0d87100a3e0d871008b3500d971006800d8710068000400016a006a006a00558b4500ff50146a00680000000168e4d871005668d4d87100558b4500ff5014a310d9710085c07410568b06ff5008c70500d97100000000006131c0c361e91827cfff833dc0d87100007466528b44240c2b05c4d8710069c02003000099f73dccd8710085c07d0231c03d1f0300007e05b81f030000a340e66d008b4424102b05c8d8710069c05802000099f73dd0d8710085c07d0231c03d570200007e05b857020000a338e66d005a31c068955a4100c3a1d0276e0068955a4100c3"
const MENU_HOOKS := [
	{"va": 0x4117a0, "to": 0x0, "op": 0xe9, "orig": "a1b0276e00", "what": "menú principal: el modo 800x600 pasa a la resolución elegida (FUN_004117a0)"},
	{"va": 0x40d6e1, "to": 0x1ae, "op": 0xe8, "orig": "e85a230000", "what": "menú principal: la imagen de 800x600 se amplía y centra en pantalla (0x40d6e1)"},
	{"va": 0x415a90, "to": 0x328, "op": 0xe9, "orig": "a1d0276e00", "what": "menú principal: el ratón se traduce al menú ampliado (OnMouseMove)"},
]
const RSRC_GROW := 0x1000
const FILE_SIZE_113 := 0x2d4000
const RESIZE_HOOK_VA := 0x4506c6   # start of the large-layout branch (mov eax,[esi+0xa90])
const RESIZE_HOOK_ORIG := "8b86900a0000"


static func validate(entries: Array) -> String:
	if entries.size() < 2:
		return "Elige al menos una resolución además de 800 x 600."
	if entries.size() > MAX_ENTRIES:
		return "Caben como mucho %d resoluciones en el menú." % MAX_ENTRIES
	if int(entries[0].w) != 800 or int(entries[0].h) != 600:
		return "La primera resolución debe ser 800 x 600."
	for i in range(1, entries.size()):
		var e: Dictionary = entries[i]
		if e.w < MIN_W or e.h < MIN_H:
			return "La resolución mínima es %dx%d." % [MIN_W, MIN_H]
		if e.w > MAX_W or e.h > MAX_H:
			return "La resolución máxima es %dx%d." % [MAX_W, MAX_H]
	return ""


static func menu_label(w: int, h: int) -> String:
	var s := "%d x %d" % [w, h]
	if s.length() > LABEL_ROOM - 1:
		s = "%dx%d" % [w, h]
	return s


static func menu_labels(entries: Array) -> Array:
	var l := []
	for e in entries:
		l.append(menu_label(e.w, e.h))
	return l


## Sorted, without duplicates, 800 x 600 first.
static func normalize(entries: Array) -> Array:
	var seen := {}
	var rest := []
	for e in entries:
		var key := "%dx%d" % [e.w, e.h]
		if seen.has(key) or (int(e.w) == 800 and int(e.h) == 600):
			continue
		seen[key] = true
		rest.append({"w": int(e.w), "h": int(e.h)})
	rest.sort_custom(func(a, b): return a.w < b.w or (a.w == b.w and a.h < b.h))
	return [{"w": 800, "h": 600}] + rest


static func largest(entries: Array) -> Vector2i:
	var m := Vector2i(1280, 1024)
	for i in range(1, entries.size()):
		m.x = maxi(m.x, int(entries[i].w))
		m.y = maxi(m.y, int(entries[i].h))
	return m


static func sha256(data: PackedByteArray) -> String:
	var ctx := HashingContext.new()
	ctx.start(HashingContext.HASH_SHA256)
	ctx.update(data)
	return ctx.finish().hex_encode()


static func foff(va: int) -> int:
	if va >= 0x401000 and va < 0x66b000:
		return va - 0x400000
	if va >= RSRC_VA and va < RSRC_VA + 0x8000:
		return va - RSRC_VA + RSRC_RAW
	return -1


static func _bytes_at(d: PackedByteArray, va: int, n: int) -> PackedByteArray:
	var o := foff(va)
	return d.slice(o, o + n)


static func _put(d: PackedByteArray, va: int, b: PackedByteArray) -> void:
	var o := foff(va)
	for i in b.size():
		d[o + i] = b[i]


static func _jmp(from_va: int, to_va: int) -> PackedByteArray:
	var b := PackedByteArray([0xe9, 0, 0, 0, 0])
	b.encode_s32(1, to_va - (from_va + 5))
	return b


static func _section_header(d: PackedByteArray, name: String) -> int:
	var pe := d.decode_u32(0x3c)
	var count := d.decode_u16(pe + 6)
	var opt := d.decode_u16(pe + 20)
	for i in count:
		var sh := pe + 24 + opt + i * 40
		if d.slice(sh, sh + name.length()).get_string_from_ascii() == name:
			return sh
	return -1


## Patches a copy of the program. Returns {ok, data, changes:[...], error}.
static func patch_exe(src: PackedByteArray, entries: Array) -> Dictionary:
	var res := {"ok": false, "data": PackedByteArray(), "changes": [], "error": ""}
	var bad := validate(entries)
	if bad != "":
		res.error = bad
		return res
	var d := src.duplicate()
	if d.size() != FILE_SIZE_113:
		res.error = "Este archivo no tiene el tamaño de Patrician3.exe 1.13 (%d bytes)." % d.size()
		return res
	# every place must still hold the original code
	var checks := []
	for h in HOOKS:
		checks.append([h.va, h.orig, h.what])
	for s in SITES:
		checks.append([s.va, s.orig, "resolución de la casilla (0x%x)" % s.va])
	for p in SMALL_PATCHES:
		checks.append([p.va, p.orig, p.what])
	checks.append([RESIZE_HOOK_VA, RESIZE_HOOK_ORIG, "rama del diseño grande"])
	for h in MENU_HOOKS:
		checks.append([h.va, h.orig, h.what])
	for c in checks:
		var want: PackedByteArray = String(c[1]).hex_decode()
		if _bytes_at(d, c[0], want.size()) != want:
			res.error = "No reconozco este Patrician3.exe (en 0x%x: %s). ¿Es la versión 1.13 de FX sin modificar?" % [c[0], c[2]]
			return res
	var tail := _bytes_at(d, 0x71c840, 0x7c0)
	for b in tail:
		if b != 0:
			res.error = "El hueco libre al final de .rsrc no está vacío (¿ya tiene otro mod?)."
			return res
	var sh := _section_header(d, ".rsrc")
	if sh < 0:
		res.error = "No encuentro la sección .rsrc."
		return res

	# 0) .rsrc grows by 0x1000 bytes (zeros) for the main-menu code
	var grow := PackedByteArray()
	grow.resize(RSRC_GROW)
	d.append_array(grow)
	# 1) new code
	_put(d, CAVE_VA, CAVE_HEX.hex_decode())
	_put(d, MENU_VA, MENU_HEX.hex_decode())
	var fx := PackedByteArray()
	fx.resize(100)
	fx.encode_u32(0, 100)                 # DDBLTFX.dwSize; fill colour 0 = black
	_put(d, 0x71d800, fx)
	var desc := PackedByteArray()
	desc.resize(108)
	desc.encode_u32(0, 108)               # DDSURFACEDESC.dwSize
	desc.encode_u32(4, 7)                 # DDSD_CAPS | DDSD_HEIGHT | DDSD_WIDTH
	desc.encode_u32(8, 600)
	desc.encode_u32(12, 800)
	desc.encode_u32(104, 0x40)            # DDSCAPS_OFFSCREENPLAIN
	_put(d, 0x71d980, desc)
	for h in MENU_HOOKS:
		var j := _jmp(h.va, MENU_VA + int(h.to))
		j[0] = int(h.op)
		_put(d, h.va, j)
		res.changes.append({"what": h.what})
	res.changes.append({"what": "código nuevo del menú, del marco y del mapa (772 bytes en 0x71c880)"})
	# 2) hooks
	for h in HOOKS:
		_put(d, h.va, _jmp(h.va, CAVE_VA + int(h.to)))
		res.changes.append({"what": h.what})
	var hook := _jmp(RESIZE_HOOK_VA, CAVE_VA + 0xd3)
	hook.append(0x90)
	_put(d, RESIZE_HOOK_VA, hook)
	res.changes.append({"what": "recolocar barra y panel al tamaño real (0x4506c6)"})
	# 3) table lookups and layout
	for s in SITES:
		_put(d, s.va, String(s.hex).hex_decode())
	res.changes.append({"what": "los 5 sitios que aplican la resolución leen la tabla nueva"})
	for p in SMALL_PATCHES:
		_put(d, p.va, String(p.new).hex_decode())
		res.changes.append({"what": p.what})
	# 4) data
	var nb := PackedByteArray([0, 0, 0, 0])
	nb.encode_u32(0, entries.size())
	_put(d, N_VA, nb)
	for i in entries.size():
		var e: Dictionary = entries[i]
		var wh := PackedByteArray()
		wh.resize(8)
		wh.encode_u32(0, int(e.w))
		wh.encode_u32(4, int(e.h))
		_put(d, TBL_VA + i * 8, wh)
		var lb := menu_label(e.w, e.h).to_ascii_buffer()
		lb.resize(LABEL_ROOM)
		_put(d, LBLSTR_VA + i * LABEL_ROOM, lb)
		var p := PackedByteArray([0, 0, 0, 0])
		p.encode_u32(0, LBLSTR_VA + i * LABEL_ROOM)
		_put(d, LBLPTR_VA + i * 4, p)
	res.changes.append({"what": "menú con %d resoluciones: %s" % [entries.size(), ", ".join(menu_labels(entries))]})
	# 5) .rsrc: whole tail loaded, readable + executable
	d.encode_u32(sh + 8, 0x7000 + RSRC_GROW)        # VirtualSize
	d.encode_u32(sh + 16, 0x7000 + RSRC_GROW)       # SizeOfRawData
	d.encode_u32(sh + 36, d.decode_u32(sh + 36) | 0xA0000020)
	var pe := d.decode_u32(0x3c)
	d.encode_u32(pe + 24 + 56, 0x31d000 + RSRC_GROW)  # SizeOfImage
	res.data = d
	res.ok = true
	return res


## Reads a patched program back on its own terms.
static func verify_exe(d: PackedByteArray, entries: Array) -> Dictionary:
	var out := {"ok": false, "count": 0, "labels": [], "hooks": 0}
	if d.size() < RSRC_RAW + 0x8000:
		return out
	out.count = _bytes_at(d, N_VA, 4).decode_u32(0)
	var labels := []
	var sizes_ok := true
	for i in out.count:
		var wh := _bytes_at(d, TBL_VA + i * 8, 8)
		labels.append(_bytes_at(d, LBLSTR_VA + i * LABEL_ROOM, LABEL_ROOM).get_string_from_ascii())
		if i < entries.size() and (wh.decode_u32(0) != int(entries[i].w) or wh.decode_u32(4) != int(entries[i].h)):
			sizes_ok = false
	out.labels = labels
	var hooks := 0
	for h in HOOKS:
		if _bytes_at(d, h.va, 5) == _jmp(h.va, CAVE_VA + int(h.to)):
			hooks += 1
	out.hooks = hooks
	var menu_ok := _bytes_at(d, MENU_VA, MENU_HEX.length() / 2) == MENU_HEX.hex_decode()
	for h in MENU_HOOKS:
		var j := _jmp(h.va, MENU_VA + int(h.to))
		j[0] = int(h.op)
		if _bytes_at(d, h.va, 5) != j:
			menu_ok = false
	out.menu = menu_ok
	var cave_ok := _bytes_at(d, CAVE_VA, CAVE_HEX.length() / 2) == CAVE_HEX.hex_decode()
	out.ok = cave_ok and menu_ok and sizes_ok and hooks == HOOKS.size() and out.count == entries.size() and labels == menu_labels(entries)
	return out


# ---------------------------------------------------------------- INI files

## The sea chart (FUN_00471780) copies its 2400 x 1800 background 1:1 into a view of
## (width − 284) x (height − 42); a bigger view used to repeat the map. The texture
## gets a black margin up to the biggest view in the list.
const CHART_W := 2400
const CHART_H := 1800
const CHART_TOP := 42


static func chart_size(entries: Array) -> Vector2i:
	var m := largest(entries)
	return Vector2i(maxi(CHART_W, m.x - SIDE_PANEL_W), maxi(CHART_H, m.y - CHART_TOP))


## The chart image with the margin: the original pixels at the top-left, the palette's
## darkest colour everywhere else.
static func chart_pad(d: PackedByteArray, nw: int, nh: int) -> PackedByteArray:
	var bi := bmp_info(d)
	if bi.is_empty() or bi.bpp != 8 or bi.comp != 0:
		return PackedByteArray()
	var w: int = bi.w
	var h: int = absi(bi.h)
	var pix: int = bi.pix
	var stride := (w + 3) & ~3
	var nstride := (nw + 3) & ~3
	var black := 0
	var best := 1 << 30
	for i in range((pix - 54) / 4):
		var sum: int = d[54 + i * 4] + d[55 + i * 4] + d[56 + i * 4]
		if sum < best:
			best = sum
			black = i
	var top_down: bool = bi.h < 0
	var body := PackedByteArray()
	body.resize(nstride * nh)
	body.fill(black)
	for r in mini(h, nh):
		var srow := pix + (r if top_down else h - 1 - r) * stride
		var drow := (r if top_down else nh - 1 - r) * nstride
		for c in mini(w, nw):
			body[drow + c] = d[srow + c]
	var header := d.slice(0, pix)
	header.encode_u32(2, header.size() + body.size())
	header.encode_s32(18, nw)
	header.encode_s32(22, -nh if top_down else nh)
	header.encode_u32(34, body.size())
	header.append_array(body)
	return header


## The large layout's files are sized for the largest resolution; the new code
## trims the bar and panel to the real size while the game runs.
static func ini_rules(entries: Array) -> Dictionary:
	var m := largest(entries)
	var bw := m.x - SIDE_PANEL_W
	var ph := m.y - TOP_ROWS
	return {
		# [SCREEN2]/[ANIM2]/[TEX30024] keep the game's own 1280 x 1024 values: the new
		# code gives every resolution its own map section (see map_* below).
		"accelMap.ini": {
			"SCREEN2": {"Size": "1280 1024"},
			"ANIM2": {"Frame0": "30024 0 0 0 0 1280 1024 0"},
		},
		"textures.ini": {
			"TEX9": {"TextureFile": "images/HauptscreenE1280.bmp", "OffsetNSize0": "0 0 %d %d" % [SIDE_PANEL_W, ph]},
			"TEX11": {"TextureFile": "images/HauptscreenA1280.bmp", "OffsetNSize0": "0 0 %d %d" % [bw, BAR_H]},
			"TEX30024": {"TextureFile": "images/Vollansichtskarte1280.bmp", "OffsetNSize0": "0 0 1280 1024"},
			# sea chart background: the 2400 x 1800 map with a black margin to the right and
			# below, as big as the widest/tallest chart view in the list
			"TEX16036": {"TextureFile": "images/Vollansichtskarte.bmp", "OffsetNSize0": "0 0 %d %d" % [chart_size(entries).x, chart_size(entries).y]},
		},
		"screenGame.ini": {
			"ANIM42": {"Frame0": "11 0 0 0 0 %d %d 0" % [bw, BAR_H]},
			"ANIM44": {"Frame0": "9 0 0 0 0 %d %d 0" % [SIDE_PANEL_W, ph], "Pos": "%d %d" % [bw, TOP_ROWS]},
		},
	}


# ---------------------------------------------------------------- full-screen map
## The full-screen sea chart is accelMap.ini's screen: its Size sets where the towns
## are drawn and clicked, and its ANIM frame draws the texture 1:1 (cropped, never
## scaled). So each resolution gets a section of its own, [SCREEN3+i]/[ANIM3+i], with
## a texture [TEX30100+i] of exactly that size; the new code (mapsec, hooked at
## 0x450757) loads the section that matches the current width/height.
const MAP_SECTION_BASE := 3
const MAP_TEX_BASE := 30100


static func map_image_name(w: int, h: int) -> String:
	return "Vollansichtskarte_%dx%d.bmp" % [w, h]


static func map_accel_block(entries: Array) -> String:
	var t := ""
	for i in range(1, entries.size()):
		var e: Dictionary = entries[i]
		var k := MAP_SECTION_BASE + i
		t += "\r\n[SCREEN%d]\r\nCount=0\r\nSize=%d %d\r\nType=normal\r\nAnimBGID=%d\r\nFontID=2\r\n" % [k, e.w, e.h, k]
		t += "\r\n[ANIM%d]\r\nCount=1\r\nFrameCount0=1\r\nFrame0=%d 0 0 0 0 %d %d 0\r\nTimerCount=1\r\nTimers=./scripts/accelMap.ini\r\nTimerIDs=0\r\n" % [k, MAP_TEX_BASE + i, e.w, e.h]
	return t


static func map_texture_block(entries: Array) -> String:
	var t := ""
	for i in range(1, entries.size()):
		var e: Dictionary = entries[i]
		t += "\r\n[TEX%d]\r\nTextureFile=images/%s\r\nUseAlpha=false\r\nCount=1\r\nOffsetNSize0=0 0 %d %d\r\n" % [MAP_TEX_BASE + i, map_image_name(e.w, e.h), e.w, e.h]
	return t


## Appends text after the file's last line, keeping CRLF.
static func append_ini(src: PackedByteArray, block: String) -> PackedByteArray:
	var n := src.size()
	while n > 0 and (src[n - 1] == 10 or src[n - 1] == 13):
		n -= 1
	var out := src.slice(0, n)
	out.append_array(("\r\n" + block).to_ascii_buffer())
	return out


## scrollmaps.ini [TEXLIST30000] lists the textures the sea chart loads: the map
## textures are added to it (Count and IDs).
static func edit_scrollmaps(src: PackedByteArray, entries: Array) -> Dictionary:
	var section := ""
	var count_done := false
	var ids_done := false
	var extra := []
	for i in range(1, entries.size()):
		extra.append(str(MAP_TEX_BASE + i))
	var out := PackedByteArray()
	var start := 0
	var n := src.size()
	while start < n:
		var end := start
		while end < n and src[end] != 10:
			end += 1
		var line := src.slice(start, end)
		var has_cr := line.size() > 0 and line[line.size() - 1] == 13
		var body := line.slice(0, line.size() - 1) if has_cr else line
		var t := body.get_string_from_ascii().strip_edges()
		if t.begins_with("[") and t.ends_with("]"):
			section = t.substr(1, t.length() - 2)
		elif section == "TEXLIST30000" and t.begins_with("Count="):
			body = ("Count=%d" % (int(t.substr(6)) + extra.size())).to_ascii_buffer()
			count_done = true
		elif section == "TEXLIST30000" and t.begins_with("IDs="):
			var ids := t.substr(4).split(" ", false)
			for x in extra:
				if not ids.has(x):
					ids.append(x)
			body = ("IDs=" + " ".join(ids)).to_ascii_buffer()
			ids_done = true
		out.append_array(body)
		if has_cr:
			out.append(13)
		if end < n:
			out.append(10)
		start = end + 1
	return {"data": out, "ok": count_done and ids_done}


## Works on raw bytes so the files' own Latin-1 characters and line ends stay.
static func edit_ini(src: PackedByteArray, rules: Dictionary) -> Dictionary:
	var out := PackedByteArray()
	var section := ""
	var done := {}
	var changed := 0
	var start := 0
	var n := src.size()
	while start < n:
		var end := start
		while end < n and src[end] != 10:
			end += 1
		var line := src.slice(start, end)
		var has_nl := end < n
		var has_cr := line.size() > 0 and line[line.size() - 1] == 13
		var body := line.slice(0, line.size() - 1) if has_cr else line
		var text := body.get_string_from_ascii().strip_edges()
		var replaced := false
		if text.begins_with("[") and text.ends_with("]"):
			section = text.substr(1, text.length() - 2)
		elif rules.has(section) and text.find("=") > 0:
			var key := text.substr(0, text.find("=")).strip_edges()
			var sec: Dictionary = rules[section]
			if sec.has(key):
				out.append_array(("%s=%s" % [key, sec[key]]).to_ascii_buffer())
				replaced = true
				changed += 1
				done[section + "/" + key] = true
		if not replaced:
			out.append_array(body)
		if has_cr:
			out.append(13)
		if has_nl:
			out.append(10)
		start = end + 1
	var missing := []
	for s in rules:
		for k in rules[s]:
			if not done.has(s + "/" + k):
				missing.append("[%s] %s" % [s, k])
	return {"data": out, "changed": changed, "missing": missing}


static func ini_value(text: String, section: String, key: String) -> String:
	var cur := ""
	for raw in text.split("\n"):
		var line := raw.strip_edges()
		if line.begins_with("[") and line.ends_with("]"):
			cur = line.substr(1, line.length() - 2)
		elif cur == section and line.begins_with(key + "="):
			return line.substr(key.length() + 1)
	return ""


# ---------------------------------------------------------------- 8-bit BMP

static func bmp_info(d: PackedByteArray) -> Dictionary:
	if d.size() < 54 or d[0] != 0x42 or d[1] != 0x4d:
		return {}
	return {"pix": d.decode_u32(10), "w": d.decode_s32(18), "h": d.decode_s32(22),
		"bpp": d.decode_u16(28), "comp": d.decode_u32(30)}


## Resizes an uncompressed 8-bit (palette) BMP, keeping its palette exactly.
## "stretch": nearest neighbour. "bar": keep `cap` columns at each end, repeat the middle.
## The full-screen map for one resolution: a W x H canvas in the palette's darkest
## colour with the 2400 x 1800 map scaled uniformly (s = min(W/2400, H/1800)) and
## centred, the same placement scaleset (0x71ca24) gives the towns.
static func map_canvas(d: PackedByteArray, nw: int, nh: int) -> PackedByteArray:
	var bi := bmp_info(d)
	if bi.is_empty() or bi.bpp != 8 or bi.comp != 0:
		return PackedByteArray()
	var w: int = bi.w
	var h: int = absi(bi.h)
	var pix: int = bi.pix
	var stride := (w + 3) & ~3
	var nstride := (nw + 3) & ~3
	var black := 0
	var best := 1 << 30
	for i in range((pix - 54) / 4):
		var sum: int = d[54 + i * 4] + d[55 + i * 4] + d[56 + i * 4]
		if sum < best:
			best = sum
			black = i
	var s := minf(nw / 2400.0, nh / 1800.0)
	var mw := int(2400.0 * s + 0.5)
	var mh := int(1800.0 * s + 0.5)
	var ox := int((nw - 2400.0 * s) / 2.0 + 0.5)
	var oy := int((nh - 1800.0 * s) / 2.0 + 0.5)
	mw = mini(mw, nw - ox)
	mh = mini(mh, nh - oy)
	var body := PackedByteArray()
	body.resize(nstride * nh)
	body.fill(black)
	var xmap := PackedInt32Array()
	xmap.resize(mw)
	for c in mw:
		xmap[c] = mini(w - 1, int(c * w / mw))
	var top_down: bool = bi.h < 0
	for r in mh:
		var sy := mini(h - 1, int(r * h / mh))      # source row counted from the top
		var srow := pix + (sy if top_down else h - 1 - sy) * stride
		var dy := oy + r
		var drow := (dy if top_down else nh - 1 - dy) * nstride + ox
		for c in mw:
			body[drow + c] = d[srow + xmap[c]]
	var header := d.slice(0, pix)
	header.encode_u32(2, header.size() + body.size())
	header.encode_s32(18, nw)
	header.encode_s32(22, -nh if top_down else nh)
	header.encode_u32(34, body.size())
	header.append_array(body)
	return header


static func resize_bmp8(d: PackedByteArray, nw: int, nh: int, mode: String = "stretch", cap: int = BAR_CAP) -> PackedByteArray:
	var bi := bmp_info(d)
	if bi.is_empty() or bi.bpp != 8 or bi.comp != 0:
		return PackedByteArray()
	var w: int = bi.w
	var h: int = absi(bi.h)
	var stride := (w + 3) & ~3
	var nstride := (nw + 3) & ~3
	var pix: int = bi.pix
	var header := d.slice(0, pix)
	var xmap := PackedInt32Array()
	xmap.resize(nw)
	for x in nw:
		if mode == "bar" and w > cap * 2:
			if x < cap:
				xmap[x] = x
			elif x >= nw - cap:
				xmap[x] = w - (nw - x)
			else:
				xmap[x] = cap + (x - cap) % (w - cap * 2)
		else:
			xmap[x] = mini(w - 1, int(x * w / nw))
	var body := PackedByteArray()
	body.resize(nstride * nh)
	for y in nh:
		var srow := pix + mini(h - 1, int(y * h / nh)) * stride
		var drow := y * nstride
		for x in nw:
			body[drow + x] = d[srow + xmap[x]]
	header.encode_u32(2, header.size() + body.size())
	header.encode_s32(18, nw)
	header.encode_s32(22, nh if bi.h > 0 else -nh)
	header.encode_u32(34, body.size())
	header.append_array(body)
	return header


static func image_rules(entries: Array) -> Array:
	var m := largest(entries)
	var out := [
		{"src": "HauptscreenA1280.bmp", "file": "HauptscreenA1280.bmp", "w": m.x - SIDE_PANEL_W, "h": BAR_H, "mode": "bar", "what": "barra superior"},
		{"src": "HauptscreenE1280.bmp", "file": "HauptscreenE1280.bmp", "w": SIDE_PANEL_W, "h": m.y - TOP_ROWS, "mode": "stretch", "what": "panel de abajo a la derecha"},
		# the game's own map, back at its original size (an older version of the mod enlarged it)
		{"src": "Vollansichtskarte1280.bmp", "file": "Vollansichtskarte1280.bmp", "w": -1, "h": -1, "mode": "copy", "what": "mapa original"},
		{"src": "Vollansichtskarte.bmp", "file": "Vollansichtskarte.bmp", "w": chart_size(entries).x, "h": chart_size(entries).y, "mode": "pad", "what": "carta de navegación con margen negro"},
	]
	# one full-screen map per resolution: the original map, uniformly scaled and centred on black
	for i in range(1, entries.size()):
		var e: Dictionary = entries[i]
		out.append({"src": "Vollansichtskarte.bmp", "file": map_image_name(e.w, e.h), "w": e.w, "h": e.h, "mode": "canvas", "what": "mapa a pantalla completa, centrado con marco negro"})
	return out


# ---------------------------------------------------------------- registry

## FUN_004299c0 reads HKLM\SOFTWARE\Ascaron\Patrizier 2 (UNTESTED / OK / INAVAILABLE).
## The new menu code no longer depends on it for resolutions, but the colour depth
## rows still do, so the file marks every mode OK (plain and WOW6432Node keys).
const REG_KEYS := ["HKEY_LOCAL_MACHINE\\SOFTWARE\\Ascaron\\Patrizier 2",
	"HKEY_LOCAL_MACHINE\\SOFTWARE\\WOW6432Node\\Ascaron\\Patrizier 2"]
const REG_MODES := ["800x600x16", "1024x768x16", "1280x1024x16", "800x600x32", "1024x768x32", "1280x1024x32"]


static func registry_file() -> PackedByteArray:
	var lines := ["Windows Registry Editor Version 5.00", ""]
	for k in REG_KEYS:
		lines.append("[%s]" % k)
		for m in REG_MODES:
			lines.append("\"%s\"=\"OK\"" % m)
		lines.append("")
	return "\r\n".join(lines).to_utf8_buffer()


# ---------------------------------------------------------------- undoing an earlier copy

## Every byte any version of this mod's program changes, with its original value
## (file offset, original bytes), plus the zero tail of .rsrc. Used to rebuild the
## untouched 1.13 program from one that already has the mod but no backup (copied by
## hand); the result must match SHA_113_FX exactly or it is not used.
const UNPATCH_REGIONS := [
	[0x298, "40680000"],
	[0x2a0, "00700000"],
	[0x170, "00d03100"],
	[0xd6e1, "e85a230000"],
	[0x117a0, "a1b0276e00"],
	[0x15a90, "a1d0276e00"],
	[0x2b4, "40000040"],
	[0x28210, "83ec08db41"],
	[0x2838b, "74"],
	[0x284e6, "dd5c2434dd442434"],
	[0x28500, "dd5c2438dd442438"],
	[0x28a43, "a02b276e"],
	[0x28db2, "d8d466"],
	[0x28de6, "d8d466"],
	[0x28e26, "d8d466"],
	[0x28e5b, "d8d466"],
	[0x29540, "8b44240453"],
	[0x295f0, "8b44240453"],
	[0x296d0, "8b44240485"],
	[0x29760, "83ec188b41"],
	[0x29880, "8b410456be"],
	[0x298d0, "8b410456be"],
	[0x4a76d, "8a411f84c07512c744244c20030000c744245058020000eb2a3c017512c744244c00040000c744245000030000eb143c027510c744244c00050000c744245000040000"],
	[0x4b0ea, "a02b276e"],
	[0x506b1, "00040000"],
	[0x506c0, "0f85ff0100008b86900a0000"],
	[0x50757, "6a02518bcc"],
	[0x50bd6, "00040000"],
	[0x50be1, "7545"],
	[0x50ddc, "00040000"],
	[0x53d57, "f37512c744241820030000c744241c58020000eb2c83fe017512c744241800040000c744241c00030000eb1583fe027510c744241800050000c744241c00040000"],
	[0x5997b, "8a411f487427487412c744243c20030000c744244058020000eb22c744243c00050000c744244000040000eb10c744243c00040000c744244000030000"],
	[0x717ac, "8b7e308b562c"],
	[0x751f9, "83b3f9ff"],
	[0x760e8, "94a4f9ff"],
	[0x85a7c, "78026a"],
	[0x869e7, "85c07512c744244820030000c744244c58020000eb2b83f8017512c744244800040000c744244c00030000eb143bc37510c744244800050000c744244c00040000"],
	[0x8a9fc, "c37512c744242420030000c744242858020000eb2c83f8017512c744242400040000c744242800030000eb1583f8027510c744242400050000c744242800040000"],
]
const RSRC_TAIL := [0x2d3840, 0x2d4000]


static func has_mod_code(d: PackedByteArray) -> bool:
	var o := foff(CAVE_VA)
	return d.size() > o + 8 and d.slice(o, o + 8) == CAVE_HEX.substr(0, 16).hex_decode()


static func recover_original(d: PackedByteArray) -> PackedByteArray:
	if not has_mod_code(d) or d.size() < RSRC_TAIL[1]:
		return PackedByteArray()
	var out := d.slice(0, FILE_SIZE_113) if d.size() > FILE_SIZE_113 else d.duplicate()
	for reg in UNPATCH_REGIONS:
		var b: PackedByteArray = String(reg[1]).hex_decode()
		for i in b.size():
			out[int(reg[0]) + i] = b[i]
	for i in range(RSRC_TAIL[0], RSRC_TAIL[1]):
		out[i] = 0
	return out if sha256(out) == SHA_113_FX else PackedByteArray()


# ---------------------------------------------------------------- game files

const BACKUP_DIR := "respaldo_resoluciones"
const MANIFEST := "manifiesto.txt"
const ARCHIVES := ["p2arch0_spa.cpr", "p2arch1_spa.cpr", "p2arch0.cpr", "p2arch1.cpr"]

## Files the mod changes or adds, relative to the game folder (besides the program
## and the per-resolution maps).
const DATA_FILES := ["scripts/accelMap.ini", "scripts/screenGame.ini", "scripts/textures.ini",
	"scripts/scrollmaps.ini", "images/HauptscreenA1280.bmp", "images/HauptscreenE1280.bmp",
	"images/Vollansichtskarte1280.bmp", "images/Vollansichtskarte.bmp"]


static func _read(path: String) -> PackedByteArray:
	if not FileAccess.file_exists(path):
		return PackedByteArray()
	return FileAccess.get_file_as_bytes(path)


static func _write(path: String, data: PackedByteArray) -> bool:
	DirAccess.make_dir_recursive_absolute(path.get_base_dir())
	var f := FileAccess.open(path, FileAccess.WRITE)
	if f == null:
		return false
	f.store_buffer(data)
	f.close()
	return FileAccess.file_exists(path)


static func _delete(path: String) -> void:
	if FileAccess.file_exists(path) or DirAccess.dir_exists_absolute(path):
		DirAccess.remove_absolute(path)


## The game's packed archive (ASCARON_ARCHIVE V0.9): from 0x20, blocks of
## {block_size (0x1000), used, count, data_size} + entries {offset, size, flag,
## name\0}, followed by data_size bytes of file data; the next block comes after.
## flag 1 = stored as is. Returns {"scripts\\accelmap.ini": [offset, size, flag]}.
static func archive_index(path: String) -> Dictionary:
	var idx := {}
	var f := FileAccess.open(path, FileAccess.READ)
	if f == null:
		return idx
	if f.get_buffer(15).get_string_from_ascii() != "ASCARON_ARCHIVE":
		return idx
	var length := f.get_length()
	var h := 0x20
	var guard := 0
	while h + 16 <= length and guard < 10000:
		guard += 1
		f.seek(h)
		var block := f.get_32()
		var _used := f.get_32()
		var count := f.get_32()
		var data_size := f.get_32()
		if block < 16 or count == 0:
			break
		var dir := f.get_buffer(block - 16)
		var p := 0
		for k in count:
			if p + 13 > dir.size():
				break
			var e := p + 12
			while e < dir.size() and dir[e] != 0:
				e += 1
			idx[dir.slice(p + 12, e).get_string_from_ascii().to_lower()] = [dir.decode_u32(p), dir.decode_u32(p + 4), dir.decode_u32(p + 8)]
			p = e + 1
		h += block + data_size
	return idx


static func archive_read(path: String, entry: Array) -> PackedByteArray:
	if int(entry[2]) != 1:
		return PackedByteArray()  # stored some other way: not read
	var f := FileAccess.open(path, FileAccess.READ)
	if f == null:
		return PackedByteArray()
	f.seek(int(entry[0]))
	return f.get_buffer(int(entry[1]))


static func read_manifest(game_dir: String) -> Dictionary:
	var m := {}
	var bdir := game_dir.path_join(BACKUP_DIR)
	if FileAccess.file_exists(bdir.path_join(MANIFEST)):
		for line in FileAccess.get_file_as_string(bdir.path_join(MANIFEST)).split("\n", false):
			var parts := line.strip_edges().split("\t")
			if parts.size() == 2 and not line.begins_with("#"):
				m[parts[1]] = parts[0]
	elif FileAccess.file_exists(bdir.path_join("Patrician3.exe")):
		# a backup from an earlier version of this tool (no list): what it holds is original
		m["Patrician3.exe"] = "copiado"
		for rel in DATA_FILES:
			if FileAccess.file_exists(bdir.path_join(rel)):
				m[rel] = "copiado"
	return m


static func write_manifest(game_dir: String, m: Dictionary) -> bool:
	var lines := ["# Archivos que cambió el mod de resoluciones de Patrician III.",
		"# copiado = el original está guardado aquí; nuevo = no existía y se borra al restaurar."]
	var keys := m.keys()
	keys.sort()
	for k in keys:
		lines.append("%s\t%s" % [m[k], k])
	return _write(game_dir.path_join(BACKUP_DIR).path_join(MANIFEST), ("\n".join(lines) + "\n").to_utf8_buffer())


static func is_installed(game_dir: String) -> bool:
	return not read_manifest(game_dir).is_empty()


## What a game folder holds: its archives and what an earlier install changed.
class GameFolder:
	var dir := ""
	var archives := []          # [[path, index], ...]
	var manifest := {}          # rel -> "copiado" | "nuevo"
	var recovered := false      # the program already had the mod (copied by hand) and was rebuilt

	func _init(game_dir: String) -> void:
		dir = game_dir
		for a in P3Patcher.ARCHIVES:
			var p := dir.path_join(a)
			if FileAccess.file_exists(p):
				var idx := P3Patcher.archive_index(p)
				if not idx.is_empty():
					archives.append([p, idx])
		manifest = P3Patcher.read_manifest(dir)

	func backup_path(rel: String) -> String:
		return dir.path_join(P3Patcher.BACKUP_DIR).path_join(rel)

	## The untouched original of a game file: the archive first (loose copies may be
	## another mod), then the copy saved by an earlier install, then the loose file
	## unless this tool created it.
	func original(rel: String) -> PackedByteArray:
		var key := rel.replace("/", "\\").to_lower()
		for a in archives:
			if a[1].has(key):
				var d := P3Patcher.archive_read(a[0], a[1][key])
				if not d.is_empty():
					return d
		if manifest.get(rel, "") == "copiado":
			var b := P3Patcher._read(backup_path(rel))
			if not b.is_empty():
				return b
		if manifest.get(rel, "") != "nuevo":
			return P3Patcher._read(dir.path_join(rel))
		return PackedByteArray()

	func original_exe() -> PackedByteArray:
		if manifest.get("Patrician3.exe", "") == "copiado":
			var b := P3Patcher._read(backup_path("Patrician3.exe"))
			if not b.is_empty():
				return b
		var cur := P3Patcher._read(dir.path_join("Patrician3.exe"))
		if P3Patcher.has_mod_code(cur):
			var orig := P3Patcher.recover_original(cur)
			recovered = not orig.is_empty()
			return orig
		return cur


# ---------------------------------------------------------------- install / restore

## Builds every file of the mod from the game's own originals. Returns {ok, log, outputs}.
static func build_outputs(g: GameFolder, entries: Array) -> Dictionary:
	var log := []
	var r := {"ok": false, "log": log, "outputs": {}}
	var bad := validate(entries)
	if bad != "":
		log.append("✗ " + bad)
		return r
	var exe := g.original_exe()
	if exe.is_empty() and FileAccess.file_exists(g.dir.path_join("Patrician3.exe")):
		log.append("✗ Este Patrician3.exe ya está modificado por otra versión de un mod y no tiene copia de seguridad. Pon otra vez el original (vuelve a instalar el juego y el parche 1.13) y prueba de nuevo.")
		return r
	if exe.is_empty():
		log.append("✗ No encuentro Patrician3.exe en " + g.dir)
		return r
	if g.recovered:
		if g.archives.is_empty():
			log.append("✗ El juego ya tiene una versión anterior de este mod copiada a mano y no encuentro p2arch0_spa.cpr para leer los originales.")
			return r
		log.append("✓ Este juego ya tenía una versión anterior del mod copiada a mano: he reconstruido el Patrician3.exe original (huella comprobada).")
	if sha256(exe) == SHA_113_FX:
		log.append("✓ Patrician3.exe es la versión 1.13 de FX (huella reconocida).")
	else:
		log.append("! Este Patrician3.exe no es la copia 1.13 de FX conocida; lo reconozco por su contenido.")
	var p := patch_exe(exe, entries)
	if not p.ok:
		log.append("✗ " + p.error)
		return r
	for c in p.changes:
		log.append("  · " + str(c.what))
	var outputs := {"Patrician3.exe": p.data}
	var srcs := {}
	for rel in DATA_FILES:
		srcs[rel] = g.original(rel)
		if srcs[rel].is_empty():
			log.append("✗ No encuentro %s en el juego (ni suelto ni dentro de p2arch0_spa.cpr)." % rel)
			return r
	log.append("✓ Archivos originales leídos del juego" + (" (de p2arch0_spa.cpr)." if not g.archives.is_empty() else "."))
	var rules := ini_rules(entries)
	for name in rules:
		var e := edit_ini(srcs["scripts/" + name], rules[name])
		if not e.missing.is_empty():
			log.append("✗ En %s no encontré: %s" % [name, ", ".join(e.missing)])
			return r
		log.append("✓ scripts/%s: %d líneas ajustadas" % [name, e.changed])
		outputs["scripts/" + name] = e.data
	outputs["scripts/accelMap.ini"] = append_ini(outputs["scripts/accelMap.ini"], map_accel_block(entries))
	outputs["scripts/textures.ini"] = append_ini(outputs["scripts/textures.ini"], map_texture_block(entries))
	var sm := edit_scrollmaps(srcs["scripts/scrollmaps.ini"], entries)
	if not sm.ok:
		log.append("✗ No pude añadir los mapas a scripts/scrollmaps.ini")
		return r
	outputs["scripts/scrollmaps.ini"] = sm.data
	log.append("✓ Mapa a pantalla completa: %d secciones y texturas nuevas" % (entries.size() - 1))
	for ir in image_rules(entries):
		var srcbmp: PackedByteArray = srcs["images/" + ir.src]
		var out := srcbmp if ir.mode == "copy" else (map_canvas(srcbmp, ir.w, ir.h) if ir.mode == "canvas" else (chart_pad(srcbmp, ir.w, ir.h) if ir.mode == "pad" else resize_bmp8(srcbmp, ir.w, ir.h, ir.mode)))
		if out.is_empty():
			log.append("✗ No pude preparar images/" + ir.file)
			return r
		outputs["images/" + ir.file] = out
	log.append("✓ %d imágenes preparadas (barra, panel, carta de navegación y un mapa por resolución)" % image_rules(entries).size())
	outputs["activar_resoluciones.reg"] = registry_file()
	r.outputs = outputs
	r.ok = true
	return r


## Installs the mod into the game folder. Backing up every file it replaces is
## mandatory: if the backup can't be made, nothing is written.
static func install(game_dir: String, entries: Array) -> Dictionary:
	var g := GameFolder.new(game_dir)
	var b := build_outputs(g, entries)
	var log: Array = b.log
	var r := {"ok": false, "log": log}
	if not b.ok:
		return r
	var outputs: Dictionary = b.outputs
	# 1) backup: files not saved yet (a reinstall keeps the first originals)
	var m: Dictionary = g.manifest.duplicate()
	var saved := 0
	for rel in outputs:
		if m.has(rel):
			continue
		var cur := game_dir.path_join(rel)
		# an earlier copy of the mod put in by hand: its loose files count as added by
		# the mod (the originals are in the game's archive), and the backup holds the
		# rebuilt original program
		if g.recovered and rel != "Patrician3.exe":
			m[rel] = "nuevo"
			continue
		if FileAccess.file_exists(cur):
			var data := g.original_exe() if (g.recovered and rel == "Patrician3.exe") else _read(cur)
			if not _write(g.backup_path(rel), data) or _read(g.backup_path(rel)) != data:
				log.append("✗ No pude hacer la copia de seguridad de %s. No he cambiado nada." % rel)
				return r
			m[rel] = "copiado"
			saved += 1
		else:
			m[rel] = "nuevo"
	if g.recovered and DirAccess.dir_exists_absolute(game_dir.path_join("images")):
		# maps left by the hand-copied version for resolutions not in this list
		for f in DirAccess.get_files_at(game_dir.path_join("images")):
			if f.begins_with("Vollansichtskarte_") and f.ends_with(".bmp") and not m.has("images/" + f):
				m["images/" + f] = "nuevo"
	if not write_manifest(game_dir, m):
		log.append("✗ No pude escribir la copia de seguridad en %s. No he cambiado nada." % game_dir.path_join(BACKUP_DIR))
		return r
	log.append("✓ Copia de seguridad de los originales en «%s» (%d archivos guardados ahora)." % [BACKUP_DIR, saved])
	# 2) the mod
	for rel in outputs:
		if not _write(game_dir.path_join(rel), outputs[rel]):
			log.append("✗ No pude escribir %s. Usa «Restaurar originales» para deshacer." % rel)
			return r
	var v := verify_exe(_read(game_dir.path_join("Patrician3.exe")), entries)
	if not v.ok:
		log.append("✗ La comprobación final del programa falló. Usa «Restaurar originales».")
		return r
	log.append("✓ Instalado: el menú del juego tendrá %d resoluciones (%s)." % [v.count, ", ".join(v.labels)])
	r.ok = true
	return r


## Puts back every original saved by install() and takes away the files it added.
static func restore(game_dir: String) -> Dictionary:
	var log := []
	var r := {"ok": false, "log": log}
	var m := read_manifest(game_dir)
	if m.is_empty():
		log.append("✗ No hay ninguna copia de seguridad del mod en esta carpeta.")
		return r
	var bdir := game_dir.path_join(BACKUP_DIR)
	for rel in m:
		if m[rel] == "copiado":
			var data := _read(bdir.path_join(rel))
			if data.is_empty() or not _write(game_dir.path_join(rel), data):
				log.append("✗ No pude devolver %s. La copia sigue en %s." % [rel, bdir])
				return r
	for rel in m:
		if m[rel] == "nuevo":
			_delete(game_dir.path_join(rel))
		else:
			_delete(bdir.path_join(rel))
	_delete(bdir.path_join(MANIFEST))
	for sub in ["scripts", "images"]:
		for base in [bdir, game_dir]:
			var d: String = base.path_join(sub)
			if DirAccess.dir_exists_absolute(d) and DirAccess.get_files_at(d).is_empty() and DirAccess.get_directories_at(d).is_empty():
				_delete(d)
	if DirAccess.dir_exists_absolute(bdir) and DirAccess.get_files_at(bdir).is_empty() and DirAccess.get_directories_at(bdir).is_empty():
		_delete(bdir)
	log.append("✓ Restaurado: el juego vuelve a estar como antes del mod (%d archivos)." % m.size())
	r.ok = true
	return r



extends Control
## Patrician III 1.13 (FX) — mod that extends the game's own options menu with more
## resolutions. The person picks their game folder; the tool reads the game's own
## files from it, always backs up what it replaces, installs, and can restore.

const PRESETS := [
	[1024, 768], [1280, 720], [1280, 800], [1280, 1024], [1366, 768], [1440, 900], [1600, 900],
	[1680, 1050], [1920, 1080], [1920, 1200], [2560, 1080], [2560, 1440], [2560, 1600],
	[3440, 1440], [3840, 2160],
]
const WARNING := "Atención: si en el juego eliges una resolución que tu pantalla o tu tarjeta gráfica no admiten, el juego se cierra de golpe (crashea) al empezar o cargar la partida. Elige solo resoluciones que tu monitor pueda mostrar. Si te pasa, abre el juego, entra en Opciones desde el menú principal y elige otra resolución antes de cargar."

var entries: Array = P3Patcher.DEFAULT_ENTRIES.duplicate(true)
var game_dir := ""
var preview: Control
var list: ItemList
var spin_w: SpinBox
var spin_h: SpinBox
var count_label: Label
var folder_label: Label
var suggest_btn: Button
var install_btn: Button
var restore_btn: Button
var warning_label: Label
var log_box: RichTextLabel
var dir_dialog: FileDialog
var _syncing := false

var shot_path := ""
var test_path := ""
var install_path := ""
var restore_path := ""
var frames := 0


func _abs(p: String) -> String:
	# Godot runs inside the project folder; a relative path means the caller's folder.
	if p.is_absolute_path():
		return p
	var base := OS.get_environment("PWD")
	if base == "":
		base = OS.get_executable_path().get_base_dir()
	return base.path_join(p).simplify_path()


func _enter_tree() -> void:
	var args := OS.get_cmdline_args() + OS.get_cmdline_user_args()
	for i in args.size():
		if i + 1 >= args.size():
			break
		match args[i]:
			"--screenshot": shot_path = _abs(args[i + 1])
			"--self-test": test_path = _abs(args[i + 1])
			"--instalar", "--make-mod": install_path = _abs(args[i + 1])
			"--restaurar": restore_path = _abs(args[i + 1])
			"--resoluciones":
				# e.g. --resoluciones 1280x720,1920x1080,2560x1440 (800 x 600 always comes first)
				var chosen := []
				for part in String(args[i + 1]).split(",", false):
					var wh := part.strip_edges().split("x")
					if wh.size() == 2 and wh[0].is_valid_int() and wh[1].is_valid_int():
						chosen.append({"w": int(wh[0]), "h": int(wh[1])})
				entries = P3Patcher.normalize(chosen)
	if shot_path != "" or test_path != "":
		get_window().unfocusable = true


## Usual places a local install ends up (Windows, or Wine on Linux). Only a suggestion:
## the person always confirms the folder.
func game_candidates() -> Array:
	var home := OS.get_environment("HOME")
	var names := ["Patrician III - Imperio de los Mares", "Patrician III", "Patrician 3", "FX Interactive/Patrician III", "FX Interactive/Patrician 3", "Ascaron/Patrician III"]
	var roots := ["C:/Program Files (x86)", "C:/Program Files", "C:/Juegos", "C:/Games"]
	if home != "":
		for prefix in [home.path_join("Games/patrician3/prefix"), home.path_join(".wine"), home.path_join("Games/patrician")]:
			roots.append(prefix.path_join("drive_c/Program Files (x86)"))
			roots.append(prefix.path_join("drive_c/Program Files"))
			roots.append(prefix.path_join("drive_c/Juegos"))
	var out := []
	for r in roots:
		for n in names:
			out.append(String(r).path_join(n))
	return out


func find_installed_game() -> String:
	for c in game_candidates():
		if FileAccess.file_exists(String(c).path_join("Patrician3.exe")):
			return c
	return ""


func _ready() -> void:
	if install_path != "" or restore_path != "":
		var r := P3Patcher.install(install_path, entries) if install_path != "" else P3Patcher.restore(restore_path)
		for line in r.log:
			print(line)
		if install_path != "" and r.ok:
			print(WARNING)
		get_tree().quit(0 if r.ok else 1)
		return
	_build_ui()
	_fill_list()
	_refresh()
	_log("[b]Listo.[/b] 1) Elige la carpeta donde está instalado el juego. 2) Marca las resoluciones. 3) Pulsa «Instalar».")


# ---------------------------------------------------------------- UI

func _panel_style(c: Color) -> StyleBoxFlat:
	var s := StyleBoxFlat.new()
	s.bg_color = c
	s.set_corner_radius_all(4)
	s.set_content_margin_all(12)
	return s


func _build_ui() -> void:
	var bg := ColorRect.new()
	bg.color = Color("2a1a0c")
	bg.set_anchors_preset(PRESET_FULL_RECT)
	add_child(bg)
	var root := VBoxContainer.new()
	root.set_anchors_preset(PRESET_FULL_RECT)
	root.offset_left = 16
	root.offset_top = 12
	root.offset_right = -16
	root.offset_bottom = -12
	root.add_theme_constant_override("separation", 10)
	add_child(root)

	var t := Label.new()
	t.text = "Patrician III · Menú de resoluciones ampliado"
	t.add_theme_font_size_override("font_size", 28)
	t.add_theme_color_override("font_color", Color("f2c14e"))
	root.add_child(t)
	var st := _label("Hasta %d resoluciones en el propio menú de Opciones del juego. Solo para Patrician III 1.13, versión de FX en español." % P3Patcher.MAX_ENTRIES)
	root.add_child(st)

	var warn := PanelContainer.new()
	warn.add_theme_stylebox_override("panel", _panel_style(Color("6b1d12")))
	warning_label = _label("⚠ " + WARNING)
	warning_label.add_theme_color_override("font_color", Color("ffe0c2"))
	warn.add_child(warning_label)
	root.add_child(warn)

	var body := HBoxContainer.new()
	body.size_flags_vertical = SIZE_EXPAND_FILL
	body.add_theme_constant_override("separation", 14)
	root.add_child(body)
	preview = preload("res://preview.gd").new()
	preview.custom_minimum_size = Vector2(420, 0)
	preview.size_flags_vertical = SIZE_EXPAND_FILL
	body.add_child(preview)

	var right := PanelContainer.new()
	right.add_theme_stylebox_override("panel", _panel_style(Color("3d2612")))
	right.size_flags_horizontal = SIZE_EXPAND_FILL
	body.add_child(right)
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 8)
	right.add_child(col)

	col.add_child(_heading("1. Carpeta del juego (obligatorio)"))
	folder_label = _label("")
	col.add_child(folder_label)
	var frow := HBoxContainer.new()
	frow.add_theme_constant_override("separation", 8)
	col.add_child(frow)
	var pick := Button.new()
	pick.text = "Elegir carpeta del juego…"
	pick.pressed.connect(func(): dir_dialog.popup_centered_ratio(0.7))
	frow.add_child(pick)
	suggest_btn = Button.new()
	suggest_btn.visible = false
	suggest_btn.pressed.connect(func(): choose_game_dir(String(suggest_btn.get_meta("dir"))))
	frow.add_child(suggest_btn)
	var found := find_installed_game()
	if found != "":
		suggest_btn.set_meta("dir", found)
		suggest_btn.text = "Usar la que he encontrado"
		suggest_btn.tooltip_text = found
		suggest_btn.visible = true

	col.add_child(_heading("2. Resoluciones del menú"))
	count_label = _label("")
	col.add_child(count_label)
	list = ItemList.new()
	list.select_mode = ItemList.SELECT_MULTI
	list.max_columns = 3
	list.same_column_width = true
	list.custom_minimum_size = Vector2(0, 130)
	list.multi_selected.connect(func(_i, _s): _list_changed())
	list.item_activated.connect(func(i): preview.current = _index_in_entries(i); preview.queue_redraw())
	col.add_child(list)
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 8)
	col.add_child(row)
	var other := _label("Otra:")
	other.autowrap_mode = TextServer.AUTOWRAP_OFF
	row.add_child(other)
	spin_w = _spin(P3Patcher.MIN_W, P3Patcher.MAX_W, "Ancho ", 1920)
	spin_h = _spin(P3Patcher.MIN_H, P3Patcher.MAX_H, "Alto ", 1080)
	row.add_child(spin_w)
	row.add_child(spin_h)
	var add := Button.new()
	add.text = "Añadir a la lista"
	add.pressed.connect(func(): add_resolution(int(spin_w.value), int(spin_h.value)))
	row.add_child(add)

	col.add_child(_heading("3. Instalar o deshacer"))
	col.add_child(_label("Antes de cambiar nada se guarda una copia de los archivos originales en la carpeta «%s» dentro del juego. Si no se puede hacer la copia, no se instala." % P3Patcher.BACKUP_DIR))
	var brow := HBoxContainer.new()
	brow.add_theme_constant_override("separation", 8)
	col.add_child(brow)
	install_btn = Button.new()
	install_btn.custom_minimum_size = Vector2(0, 44)
	install_btn.size_flags_horizontal = SIZE_EXPAND_FILL
	install_btn.add_theme_font_size_override("font_size", 18)
	install_btn.pressed.connect(install)
	brow.add_child(install_btn)
	restore_btn = Button.new()
	restore_btn.text = "Restaurar originales"
	restore_btn.custom_minimum_size = Vector2(0, 44)
	restore_btn.pressed.connect(restore)
	brow.add_child(restore_btn)

	log_box = RichTextLabel.new()
	log_box.bbcode_enabled = true
	log_box.scroll_following = true
	log_box.size_flags_vertical = SIZE_EXPAND_FILL
	log_box.custom_minimum_size = Vector2(0, 100)
	log_box.add_theme_stylebox_override("normal", _panel_style(Color("1c1108")))
	col.add_child(log_box)

	dir_dialog = FileDialog.new()
	dir_dialog.file_mode = FileDialog.FILE_MODE_OPEN_DIR
	dir_dialog.access = FileDialog.ACCESS_FILESYSTEM
	dir_dialog.use_native_dialog = true
	dir_dialog.title = "Elige la carpeta del juego (donde está Patrician3.exe)"
	dir_dialog.dir_selected.connect(choose_game_dir)
	add_child(dir_dialog)


func _heading(s: String) -> Label:
	var l := Label.new()
	l.text = s
	l.add_theme_font_size_override("font_size", 18)
	l.add_theme_color_override("font_color", Color("f2c14e"))
	return l


func _label(s: String) -> Label:
	var l := Label.new()
	l.text = s
	l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	l.add_theme_color_override("font_color", Color("e9d6a8"))
	return l


func _spin(lo: int, hi: int, prefix: String, v: int) -> SpinBox:
	var s := SpinBox.new()
	s.min_value = lo
	s.max_value = hi
	s.step = 1
	s.value = v
	s.prefix = prefix
	s.custom_minimum_size = Vector2(140, 0)
	return s


func _log(s: String) -> void:
	log_box.append_text(s + "\n")


func _log_result(r: Dictionary) -> void:
	for line in r.log:
		var s: String = line
		if s.begins_with("✗"):
			s = "[color=#ff8a65]%s[/color]" % s
		_log(s)


# ---------------------------------------------------------------- state

func _item_size(i: int) -> Vector2i:
	return list.get_item_metadata(i)


func _fill_list() -> void:
	_syncing = true
	list.clear()
	var sizes := []
	for p in PRESETS:
		sizes.append(Vector2i(p[0], p[1]))
	for e in entries:
		var v := Vector2i(e.w, e.h)
		if v != Vector2i(800, 600) and not sizes.has(v):
			sizes.append(v)
	sizes.sort_custom(func(a, b): return a.x < b.x or (a.x == b.x and a.y < b.y))
	for v in sizes:
		var i := list.add_item("%d x %d" % [v.x, v.y])
		list.set_item_metadata(i, v)
		for e in entries:
			if Vector2i(e.w, e.h) == v:
				list.select(i, false)
	_syncing = false
	_list_changed()


func _list_changed() -> void:
	if _syncing:
		return
	var chosen := []
	for i in list.get_selected_items():
		var v := _item_size(i)
		chosen.append({"w": v.x, "h": v.y})
	entries = P3Patcher.normalize(chosen)
	_refresh()


func _index_in_entries(item: int) -> int:
	var v := _item_size(item)
	for k in entries.size():
		if Vector2i(entries[k].w, entries[k].h) == v:
			return k
	return 0


func add_resolution(w: int, h: int) -> void:
	var chosen := entries.duplicate(true)
	chosen.append({"w": w, "h": h})
	entries = P3Patcher.normalize(chosen)
	_fill_list()


## Pick exactly these sizes (besides 800 x 600), as a person would in the list.
func choose(sizes: Array) -> void:
	_syncing = true
	list.deselect_all()
	for i in list.item_count:
		if sizes.has(_item_size(i)):
			list.select(i, false)
	_syncing = false
	_list_changed()


func choose_game_dir(path: String) -> void:
	if not FileAccess.file_exists(path.path_join("Patrician3.exe")):
		_log("[color=#ff8a65]En «%s» no está Patrician3.exe. Elige la carpeta donde está instalado el juego.[/color]" % path)
		return
	game_dir = path
	_log("Carpeta del juego: " + path)
	if P3Patcher.is_installed(path):
		_log("Esta carpeta ya tiene el mod instalado (hay copia de seguridad). Puedes reinstalar con otra lista o restaurar los originales.")
	_refresh()


func _refresh() -> void:
	preview.set_entries(entries)
	count_label.text = "El menú tendrá %d resoluciones: %s" % [entries.size(), ", ".join(P3Patcher.menu_labels(entries))]
	if game_dir == "":
		folder_label.text = "Todavía no has elegido la carpeta del juego (la que contiene Patrician3.exe)."
	else:
		folder_label.text = game_dir + ("   · mod instalado" if P3Patcher.is_installed(game_dir) else "")
	var bad := P3Patcher.validate(entries)
	install_btn.disabled = bad != "" or game_dir == ""
	install_btn.text = bad if bad != "" else ("Elige primero la carpeta del juego" if game_dir == "" else "Instalar en el juego")
	restore_btn.disabled = game_dir == "" or not P3Patcher.is_installed(game_dir)


func install() -> Dictionary:
	if game_dir == "":
		return {"ok": false, "log": ["✗ Elige primero la carpeta del juego."]}
	_log("\n[b]Instalando…[/b]")
	var r := P3Patcher.install(game_dir, entries)
	_log_result(r)
	if r.ok:
		_log("[color=#a5d6a7][b]Hecho.[/b] En el juego, Opciones → Resolución de pantalla: los botones − y + recorren toda la lista. Se aplica al empezar o cargar una partida. La tecla M abre la carta de navegación.[/color]")
		_log("[color=#ffcc80]%s[/color]" % WARNING)
	_refresh()
	return r


func restore() -> Dictionary:
	if game_dir == "":
		return {"ok": false, "log": ["✗ Elige primero la carpeta del juego."]}
	_log("\n[b]Restaurando los originales…[/b]")
	var r := P3Patcher.restore(game_dir)
	_log_result(r)
	_refresh()
	return r


# ---------------------------------------------------------------- checks

func _process(_delta: float) -> void:
	if shot_path == "" and test_path == "":
		return
	frames += 1
	if test_path != "" and frames == 30:
		_run_self_test()
	if shot_path != "" and frames >= 120:
		var img := get_viewport().get_texture().get_image()
		DirAccess.make_dir_recursive_absolute(shot_path.get_base_dir())
		img.save_png(shot_path)
		shot_path = ""
		if test_path == "":
			get_tree().quit()


## A small stand-in game folder for the self-test, made from the local copies in
## originales/ (kept out of the repository): the program plus loose scripts/images.
func _make_test_game() -> String:
	var src := ProjectSettings.globalize_path("res://originales")
	var dst := ProjectSettings.globalize_path("res://salida/autoprueba_juego")
	if P3Patcher.is_installed(dst):
		P3Patcher.restore(dst)
	if not FileAccess.file_exists(src.path_join("Patrician3.exe")):
		return ""
	var files := ["Patrician3.exe"]
	for f in DirAccess.get_files_at(src.path_join("scripts")):
		files.append("scripts/" + f)
	for f in DirAccess.get_files_at(src.path_join("images")):
		files.append("images/" + f)
	for rel in files:
		P3Patcher._write(dst.path_join(rel), P3Patcher._read(src.path_join(rel)))
	return dst


func _run_self_test() -> void:
	var steps := []
	var tg := _make_test_game()
	var original_exe := P3Patcher.sha256(P3Patcher._read(tg.path_join("Patrician3.exe"))) if tg != "" else ""
	# move: choose the game folder and a set of resolutions, as a person would
	choose_game_dir(tg)
	choose([Vector2i(1280, 720), Vector2i(1366, 768), Vector2i(1600, 900), Vector2i(1920, 1080), Vector2i(2560, 1440), Vector2i(3440, 1440)])
	var labels: Array = preview.labels()
	steps.append({"step": "move", "passed": tg != "" and game_dir == tg and entries.size() == 7 and labels[6] == "3440 x 1440" and not install_btn.disabled,
		"detail": "eligió la carpeta del juego de prueba y 6 resoluciones; menú: %s" % ", ".join(labels)})

	# act: install (mandatory backup), check the game files, then restore the originals
	var ok := false
	var detail := "sin carpeta de prueba (falta originales/)"
	if tg != "":
		var r := install()
		var v := P3Patcher.verify_exe(P3Patcher._read(tg.path_join("Patrician3.exe")), entries)
		var m := P3Patcher.read_manifest(tg)
		var backup_exe := P3Patcher.sha256(P3Patcher._read(tg.path_join(P3Patcher.BACKUP_DIR).path_join("Patrician3.exe")))
		var accel := FileAccess.get_file_as_string(tg.path_join("scripts/accelMap.ini"))
		var map := P3Patcher.bmp_info(P3Patcher._read(tg.path_join("images/Vollansichtskarte_3440x1440.bmp")))
		var installed: bool = r.ok and v.ok and v.count == 7 and m.get("Patrician3.exe") == "copiado" \
			and m.get("images/Vollansichtskarte_3440x1440.bmp") == "nuevo" and backup_exe == original_exe \
			and P3Patcher.ini_value(accel, "SCREEN9", "Size") == "3440 1440" and map.get("w") == 3440
		var rr := restore()
		var back := P3Patcher.sha256(P3Patcher._read(tg.path_join("Patrician3.exe")))
		var restored: bool = rr.ok and back == original_exe and not FileAccess.file_exists(tg.path_join("images/Vollansichtskarte_3440x1440.bmp")) \
			and not P3Patcher.is_installed(tg)
		ok = installed and restored
		detail = "instalado con copia de seguridad (%d archivos en la lista, exe original guardado: %s), %d entradas en el menú; restaurado: exe original %s, archivos añadidos borrados %s" % [m.size(), str(backup_exe == original_exe), v.count, str(back == original_exe), str(restored)]
	steps.append({"step": "act", "passed": ok, "detail": detail})

	var hud_ok: bool = preview.is_visible_in_tree() and warning_label.is_visible_in_tree() and warning_label.text.contains("crashea") and install_btn.is_visible_in_tree() and restore_btn.is_visible_in_tree()
	steps.append({"step": "hud", "passed": hud_ok, "detail": "vista del menú, aviso de resoluciones incompatibles, carpeta, lista, Instalar y Restaurar"})

	DirAccess.make_dir_recursive_absolute(test_path.get_base_dir())
	var f := FileAccess.open(test_path, FileAccess.WRITE)
	if f:
		f.store_string(JSON.stringify({"version": 1, "steps": steps}, "  "))
		f.close()
	test_path = ""
	# back to a clean window for the picture
	game_dir = ""
	entries = P3Patcher.DEFAULT_ENTRIES.duplicate(true)
	_fill_list()
	if shot_path == "":
		get_tree().quit()

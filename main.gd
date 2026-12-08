extends Control
## Patrician III — the game's own options menu with a longer list of resolutions.
## This window only picks the list and writes the game's modified files; the mod
## itself is just those files in the game folder.

const PRESETS := [
	[1024, 768], [1280, 720], [1280, 800], [1280, 1024], [1366, 768], [1440, 900], [1600, 900],
	[1680, 1050], [1920, 1080], [1920, 1200], [2560, 1080], [2560, 1440], [2560, 1600],
	[3440, 1440], [3840, 2160],
]
const MOD_FOLDER := "res://mod"

var entries: Array = P3Patcher.DEFAULT_ENTRIES.duplicate(true)
var game_dir := ""
var preview: Control
var list: ItemList
var spin_w: SpinBox
var spin_h: SpinBox
var count_label: Label
var source_label: Label
var install_check: CheckBox
var dest_label: Label
var log_box: RichTextLabel
var make_btn: Button
var dir_dialog: FileDialog
var _syncing := false

var shot_path := ""
var test_path := ""
var make_path := ""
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
			"--make-mod": make_path = _abs(args[i + 1])
			"--resoluciones":
				# e.g. --resoluciones 1280x720,1920x1080,2560x1440 (800 x 600 is always first)
				var chosen := []
				for part in String(args[i + 1]).split(",", false):
					var wh := part.strip_edges().split("x")
					if wh.size() == 2 and wh[0].is_valid_int() and wh[1].is_valid_int():
						chosen.append({"w": int(wh[0]), "h": int(wh[1])})
				entries = P3Patcher.normalize(chosen)
	if shot_path != "" or test_path != "":
		get_window().unfocusable = true


## Usual places a local install ends up (Windows, or Wine on Linux).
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
		# The installed game keeps scripts/ and images/ inside p2arch0_spa.cpr; only the program is loose.
		if FileAccess.file_exists(String(c).path_join("Patrician3.exe")):
			return c
	return ""


func originals_dir() -> String:
	return ProjectSettings.globalize_path("res://originales")


func default_out_dir() -> String:
	return ProjectSettings.globalize_path(MOD_FOLDER).path_join("Patrician3_menu_%d_resoluciones" % entries.size())


func _ready() -> void:
	if make_path != "":
		var r := P3Patcher.build_mod(originals_dir(), make_path, entries)
		for line in r.log:
			print(line)
		get_tree().quit(0 if r.ok else 1)
		return
	_build_ui()
	_fill_list()
	var found := find_installed_game()
	if found != "":
		game_dir = found
		_log("[color=#a5d6a7]Juego instalado encontrado en %s: se usará tu Patrician3.exe.[/color]" % found)
	_refresh()
	_log("[b]Listo.[/b] Marca en la lista las resoluciones que quieres en el menú de Opciones del juego (además de 800 x 600) y pulsa «Crear archivos del juego».")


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

	var head := HBoxContainer.new()
	head.add_theme_constant_override("separation", 14)
	root.add_child(head)
	var icon := TextureRect.new()
	icon.custom_minimum_size = Vector2(56, 56)
	icon.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	icon.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	var img := Image.load_from_file(originals_dir().path_join("p3-icon-hd.png"))
	if img != null:
		icon.texture = ImageTexture.create_from_image(img)
	head.add_child(icon)
	var titles := VBoxContainer.new()
	head.add_child(titles)
	var t := Label.new()
	t.text = "Patrician III · Menú de resoluciones ampliado"
	t.add_theme_font_size_override("font_size", 28)
	t.add_theme_color_override("font_color", Color("f2c14e"))
	titles.add_child(t)
	var st := Label.new()
	st.text = "Hasta %d resoluciones en el propio menú de Opciones del juego (versión 1.13 de FX en español)." % P3Patcher.MAX_ENTRIES
	st.add_theme_color_override("font_color", Color("e9d6a8"))
	titles.add_child(st)

	var body := HBoxContainer.new()
	body.size_flags_vertical = SIZE_EXPAND_FILL
	body.add_theme_constant_override("separation", 14)
	root.add_child(body)
	preview = preload("res://preview.gd").new()
	preview.custom_minimum_size = Vector2(440, 0)
	preview.size_flags_vertical = SIZE_EXPAND_FILL
	body.add_child(preview)

	var right := PanelContainer.new()
	right.add_theme_stylebox_override("panel", _panel_style(Color("3d2612")))
	right.size_flags_horizontal = SIZE_EXPAND_FILL
	body.add_child(right)
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 8)
	right.add_child(col)

	col.add_child(_heading("1. Resoluciones del menú"))
	count_label = _label("")
	col.add_child(count_label)
	list = ItemList.new()
	list.select_mode = ItemList.SELECT_MULTI
	list.max_columns = 3
	list.same_column_width = true
	list.custom_minimum_size = Vector2(0, 150)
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

	col.add_child(_heading("2. Archivos del juego"))
	source_label = _label("")
	col.add_child(source_label)
	var srow := HBoxContainer.new()
	col.add_child(srow)
	var pick_game := Button.new()
	pick_game.text = "Usar mi carpeta del juego…"
	pick_game.pressed.connect(func(): dir_dialog.popup_centered_ratio(0.7))
	srow.add_child(pick_game)
	var use_bundled := Button.new()
	use_bundled.text = "Usar los originales incluidos"
	use_bundled.pressed.connect(func(): game_dir = ""; install_check.button_pressed = false; _refresh())
	srow.add_child(use_bundled)
	install_check = CheckBox.new()
	install_check.text = "Instalar directamente en la carpeta del juego (guarda copia de los originales)"
	install_check.toggled.connect(func(_b): _refresh())
	col.add_child(install_check)
	dest_label = _label("")
	col.add_child(dest_label)

	make_btn = Button.new()
	make_btn.custom_minimum_size = Vector2(0, 46)
	make_btn.add_theme_font_size_override("font_size", 20)
	make_btn.pressed.connect(create_mod)
	col.add_child(make_btn)

	log_box = RichTextLabel.new()
	log_box.bbcode_enabled = true
	log_box.scroll_following = true
	log_box.size_flags_vertical = SIZE_EXPAND_FILL
	log_box.custom_minimum_size = Vector2(0, 110)
	log_box.add_theme_stylebox_override("normal", _panel_style(Color("1c1108")))
	col.add_child(log_box)

	dir_dialog = FileDialog.new()
	dir_dialog.file_mode = FileDialog.FILE_MODE_OPEN_DIR
	dir_dialog.access = FileDialog.ACCESS_FILESYSTEM
	dir_dialog.use_native_dialog = true
	dir_dialog.title = "Elige la carpeta del juego (donde está Patrician3.exe)"
	dir_dialog.dir_selected.connect(_game_dir_chosen)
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


func current_out_dir() -> String:
	if install_check.button_pressed and game_dir != "":
		return game_dir
	return default_out_dir()


func _refresh() -> void:
	preview.set_entries(entries)
	count_label.text = "El menú tendrá %d resoluciones: %s" % [entries.size(), ", ".join(P3Patcher.menu_labels(entries))]
	if game_dir == "":
		source_label.text = "Se usa el Patrician3.exe 1.13 de FX incluido aquí."
		install_check.disabled = true
	else:
		source_label.text = "Se usa tu Patrician3.exe: " + game_dir
		install_check.disabled = false
	if install_check.button_pressed and game_dir != "":
		dest_label.text = "Se instalará en la carpeta del juego; los originales quedan en «respaldo_resoluciones»."
	else:
		dest_label.text = "Se guardará en: " + current_out_dir()
	var bad := P3Patcher.validate(entries)
	make_btn.disabled = bad != ""
	make_btn.text = bad if bad != "" else "Crear archivos del juego"


func _game_dir_chosen(path: String) -> void:
	if not FileAccess.file_exists(path.path_join("Patrician3.exe")):
		_log("[color=#ff8a65]En esa carpeta no está Patrician3.exe.[/color]")
		return
	game_dir = path
	_log("Carpeta del juego: " + path)
	_refresh()


func create_mod() -> Dictionary:
	var src := game_dir if game_dir != "" else originals_dir()
	var install := install_check.button_pressed and game_dir != ""
	var out := current_out_dir()
	var backup := game_dir.path_join("respaldo_resoluciones") if install else ""
	_log("\n[b]Creando los archivos del juego…[/b]")
	var r := P3Patcher.build_mod(src, out, entries, backup, originals_dir())
	for line in r.log:
		var s: String = line
		if s.begins_with("✗"):
			s = "[color=#ff8a65]%s[/color]" % s
		_log(s)
	if r.ok:
		var where := "Ya está instalado." if install else "Copia el contenido de %s dentro de la carpeta del juego (sustituye los archivos)." % out
		_log("[color=#a5d6a7][b]Hecho.[/b] %s En Opciones, los botones − y + recorren toda la lista; la resolución se aplica al empezar o cargar una partida, o al momento si cambias dentro de la partida.[/color]" % where)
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


func _run_self_test() -> void:
	var steps := []
	# move: pick a different set of resolutions in the list, as a person would
	var before := entries.size()
	choose([Vector2i(1280, 720), Vector2i(1366, 768), Vector2i(1600, 900), Vector2i(1920, 1080), Vector2i(2560, 1440), Vector2i(3440, 1440)])
	var labels: Array = preview.labels()
	steps.append({"step": "move", "passed": entries.size() == 7 and labels[6] == "3440 x 1440" and before != 7,
		"detail": "marcó 6 resoluciones en la lista; el menú pasa de %d a %d entradas: %s" % [before, entries.size(), ", ".join(labels)]})

	# act: write the game's files and read every change back from them
	var out := ProjectSettings.globalize_path("res://salida/autoprueba")
	var r := P3Patcher.build_mod(originals_dir(), out, entries)
	for line in r.log:
		_log(str(line))
	var ok: bool = r.ok
	var detail := "no se pudo crear: " + str(r.log)
	if ok:
		var v := P3Patcher.verify_exe(FileAccess.get_file_as_bytes(out.path_join("Patrician3.exe")), entries)
		var accel := FileAccess.get_file_as_string(out.path_join("scripts/accelMap.ini"))
		var game := FileAccess.get_file_as_string(out.path_join("scripts/screenGame.ini"))
		var bar := P3Patcher.bmp_info(FileAccess.get_file_as_bytes(out.path_join("images/HauptscreenA1280.bmp")))
		var pan := P3Patcher.bmp_info(FileAccess.get_file_as_bytes(out.path_join("images/HauptscreenE1280.bmp")))
		var tex := FileAccess.get_file_as_string(out.path_join("scripts/textures.ini"))
		var sm := FileAccess.get_file_as_string(out.path_join("scripts/scrollmaps.ini"))
		var map := P3Patcher.bmp_info(FileAccess.get_file_as_bytes(out.path_join("images/Vollansichtskarte_3440x1440.bmp")))
		ok = v.ok and v.count == 7 and v.hooks == 7 \
			and P3Patcher.ini_value(accel, "SCREEN9", "Size") == "3440 1440" \
			and P3Patcher.ini_value(accel, "ANIM9", "Frame0") == "30106 0 0 0 0 3440 1440 0" \
			and P3Patcher.ini_value(tex, "TEX30106", "OffsetNSize0") == "0 0 3440 1440" \
			and sm.contains("30101 30102 30103 30104 30105 30106") \
			and map.get("w") == 3440 and map.get("h") == 1440 \
			and P3Patcher.ini_value(game, "ANIM42", "Frame0") == "11 0 0 0 0 3156 42 0" \
			and bar.get("w") == 3156 and pan.get("h") == 840
		detail = "programa: %d entradas en el menú (%s), %d desvíos; barra %d px y panel %d px para la mayor; mapa a pantalla completa de 3440x1440 en su sección SCREEN9 con textura 30106 de %dx%d" % [v.count, ", ".join(v.labels), v.hooks, bar.get("w", 0), pan.get("h", 0), map.get("w", 0), map.get("h", 0)]
	steps.append({"step": "act", "passed": ok, "detail": detail})

	var hud_ok: bool = preview.is_visible_in_tree() and preview.size.x > 100 and make_btn.is_visible_in_tree() and log_box.get_parsed_text().contains("Comprobado")
	steps.append({"step": "hud", "passed": hud_ok, "detail": "vista del menú de Opciones con la lista, botón y registro con la comprobación"})

	DirAccess.make_dir_recursive_absolute(test_path.get_base_dir())
	var f := FileAccess.open(test_path, FileAccess.WRITE)
	if f:
		f.store_string(JSON.stringify({"version": 1, "steps": steps}, "  "))
		f.close()
	test_path = ""
	# back to the default list for the picture
	entries = P3Patcher.DEFAULT_ENTRIES.duplicate(true)
	_fill_list()
	if shot_path == "":
		get_tree().quit()

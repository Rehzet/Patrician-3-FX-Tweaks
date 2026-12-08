extends Control
## Draws the game's options menu with the extended resolution list, and the
## game screen layout for the selected entry.

var entries: Array = P3Patcher.DEFAULT_ENTRIES.duplicate(true)
var current := 5
var font: Font

const WOOD := Color("8a5a2b")
const WOOD_DARK := Color("4a2c12")
const PARCH := Color("e9d6a8")
const PARCH_DARK := Color("c9ad74")
const INK := Color("3b2410")
const GOLD := Color("f2c14e")
const SEA := Color("2f5d73")


func _ready() -> void:
	font = get_theme_default_font()


func set_entries(e: Array) -> void:
	entries = e.duplicate(true)
	current = clampi(current, 0, entries.size() - 1)
	queue_redraw()


func labels() -> Array:
	return P3Patcher.menu_labels(entries)


func _text(pos: Vector2, s: String, sz: int, col: Color, align := HORIZONTAL_ALIGNMENT_LEFT, width := -1.0) -> void:
	draw_string(font, pos, s, align, width, sz, col)


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), WOOD_DARK)
	var rows := entries.size()
	var m := Rect2(20, 20, size.x - 40, 130 + rows * 26)
	draw_rect(m, WOOD)
	draw_rect(m.grow(-8), PARCH)
	draw_rect(m.grow(-8), WOOD_DARK, false, 2.0)
	_text(m.position + Vector2(0, 44), "Opciones", 24, INK, HORIZONTAL_ALIGNMENT_CENTER, m.size.x)
	# the row as the game draws it: [-]  label  [+]
	var row := Rect2(m.position.x + 24, m.position.y + 62, m.size.x - 48, 32)
	_text(row.position + Vector2(0, 22), "Resolución", 16, INK)
	var l := labels()
	var cx := row.position.x + 110
	draw_circle(Vector2(cx, row.position.y + 16), 10, GOLD if current > 0 else PARCH_DARK)
	_text(Vector2(cx - 5, row.position.y + 22), "−", 16, INK)
	_text(Vector2(cx + 14, row.position.y + 22), l[current], 16, INK, HORIZONTAL_ALIGNMENT_CENTER, row.size.x - 150)
	var px := row.end.x - 12
	draw_circle(Vector2(px, row.position.y + 16), 10, GOLD if current < rows - 1 else PARCH_DARK)
	_text(Vector2(px - 6, row.position.y + 22), "+", 16, INK)
	# every entry the buttons step through
	for i in rows:
		var r := Rect2(m.position.x + 24, m.position.y + 104 + i * 26, m.size.x - 48, 22)
		draw_rect(r, GOLD if i == current else (PARCH_DARK if i > 0 else PARCH))
		_text(r.position + Vector2(10, 17), l[i], 14, INK)
		if i > 0:
			_text(r.position + Vector2(0, 17), "NUEVA", 11, WOOD_DARK, HORIZONTAL_ALIGNMENT_RIGHT, r.size.x - 8)
	# the game screen at the selected size
	var e: Dictionary = entries[current]
	var top := m.end.y + 24
	_text(Vector2(20, top), "Partida a %d x %d" % [e.w, e.h], 15, PARCH)
	var avail := Vector2(size.x - 40, size.y - top - 40)
	if avail.y < 40:
		return
	var sc := minf(avail.x / e.w, avail.y / e.h)
	var screen := Rect2(Vector2(20, top + 12), Vector2(e.w, e.h) * sc)
	draw_rect(screen, SEA)
	if int(e.w) == 800:
		_text(screen.position + Vector2(8, 20), "diseño original de 800 x 600", 12, PARCH)
		return
	var bw: int = e.w - P3Patcher.SIDE_PANEL_W
	draw_rect(Rect2(screen.position, Vector2(bw, P3Patcher.BAR_H) * sc), Color("c98f4c"))
	draw_rect(Rect2(screen.position + Vector2(bw, 0) * sc, Vector2(P3Patcher.SIDE_PANEL_W, P3Patcher.TOP_ROWS) * sc), Color("6b4423"))
	draw_rect(Rect2(screen.position + Vector2(bw, P3Patcher.TOP_ROWS) * sc, Vector2(P3Patcher.SIDE_PANEL_W, e.h - P3Patcher.TOP_ROWS) * sc), Color("b9824a"))
	draw_rect(screen, GOLD, false, 2.0)
	_text(Vector2(20, screen.end.y + 16), "barra %d px · panel %d x %d px (se ajustan solos en el juego)" % [bw, P3Patcher.SIDE_PANEL_W, e.h - P3Patcher.TOP_ROWS], 12, PARCH_DARK)

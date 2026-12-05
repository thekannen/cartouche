extends Node

# The fixture's main scene: quits on its own after 120 frames, so the runner
# can tell "Godot exited by itself" from "killed by the timeout".

const FRAMES = 120
const MANAGE_LABEL = "Manage Mods…"
const RESTART_LABEL = "Restart Wonderdraft to Apply"
const PAUSED_LINE = "Mods paused: Wonderdraft changed. Open Manage Mods…, then Restart to Apply."
const EXIT_INDEX = 1
const EXIT_ID = 42

const MODS_BUTTON = "Cartouche_Mods_Button"
const DOCK_WAIT_MS = 1100

var _frames = 0
var _check_manager_menu = false
# CARTOUCHE_FIXTURE_MENU: "1" the Mods button, "status" with a planned mod's
# status line, "paused" the line for a plan of another Wonderdraft,
# "fallback" a bar without New_Button (items after Exit), "icons" the mods'
# icons on their status lines.
var _menu_mode = ""
var _check_restart_guard = false
var _check_dock = false
var _values_changed = false
var _dock_step = 0
var _dock_at = 0
var _dock_label = null
var _theme = null
var _editor = null
var _popup = null
var _bar = null


func _ready():
	_menu_mode = OS.get_environment("CARTOUCHE_FIXTURE_MENU")
	_check_manager_menu = _menu_mode != ""
	_check_restart_guard = OS.get_environment("CARTOUCHE_FIXTURE_RESTART") != ""
	_check_dock = OS.get_environment("CARTOUCHE_FIXTURE_DOCK") != ""


func _process(delta):
	_frames += 1
	if _check_manager_menu:
		_test_menu()
	if _check_restart_guard and _frames == 3:
		_test_restart_guard()
	if _check_dock:
		_test_dock()
	if _frames == 1 and _editor == null and OS.get_environment("CARTOUCHE_FIXTURE_PANEL_VALUES") != "":
		_make_dock_editor()  # the dock is in the tree only with an editor
	if not _values_changed and OS.get_environment("CARTOUCHE_FIXTURE_PANEL_VALUES") != "":
		# Once the dock is in the tree (the loader's first tick): Godot 3.0's
		# Range sends value_changed only from a control inside the tree, and a
		# user can only click one that is shown.
		if get_node("/root/Cartouche")._dock.is_inside_tree():
			_values_changed = true
			_change_panel_values()
	var last = FRAMES
	if _check_manager_menu:
		last = 160
	if _check_dock:
		last = 100000  # the dock checks quit on their own (time-based)
	if _frames >= last:
		get_tree().quit()


# The loader's restart guard against a fake `global` (version_host.gd): null
# is_modified (no map open) may restart; true may not; false may.
func _test_restart_guard():
	var loader = get_node("/root/Cartouche")
	var host = get_node("/root/global")
	var no_map = loader._can_restart()
	host.is_modified = true
	var modified = loader._can_restart()
	host.is_modified = false
	var saved = loader._can_restart()
	# A `global` without is_modified at all (a future rename): refuse.
	host.name = "global_old"
	var script = GDScript.new()
	script.source_code = "extends Node\n\nfunc handle_quit():\n\tpass\n\nfunc is_busy():\n\treturn false\n"
	script.reload()
	var renamed = Node.new()
	renamed.set_script(script)
	renamed.name = "global"
	get_tree().get_root().add_child(renamed)
	var absent = loader._can_restart()
	print("fixture: restart no-map %s modified %s saved %s absent %s" % [str(no_map), str(modified), str(saved), str(absent)])


func _test_menu():
	if _frames == 1:
		_make_editor_menu()
	elif _frames == 70:
		if not _check_menu():
			return
		_editor.queue_free()
	elif _frames == 72:
		_make_editor_menu()
	elif _frames == 145 and _check_menu():
		# Wonderdraft's own Exit: the loader must ignore it.
		_press(_popup, "Exit")
	elif _frames == 146:
		if _message_visible():
			printerr("fixture: the loader handled Wonderdraft's Exit item")
			return
		_press(_our_popup(), MANAGE_LABEL)
	elif _frames == 148:
		if _message_visible():
			print("fixture: menu survived editor rebuild and showed launch feedback")
			get_node("/root/Cartouche/CartoucheMessages").get_child(0).hide()
			_register_test_manager()
			_press(_our_popup(), MANAGE_LABEL)


func _message_visible():
	if not has_node("/root/Cartouche/CartoucheMessages"):
		return false
	var overlay = get_node("/root/Cartouche/CartoucheMessages")
	if overlay.get_child_count() == 0:
		return false
	var dialog = overlay.get_child(0)
	return overlay.layer > 0 and dialog is AcceptDialog and dialog.visible


# A click on an item: Godot's PopupMenu emits id_pressed, then index_pressed.
func _press(popup, label):
	var index = _index_in(popup, label)
	popup.emit_signal("id_pressed", popup.get_item_id(index))
	popup.emit_signal("index_pressed", index)


func _index_in(popup, label):
	for i in range(popup.get_item_count()):
		if popup.get_item_text(i) == label:
			return i
	return -1


# The popup Cartouche's items live in: the Mods button's, or Wonderdraft's
# own Menu in the fallback.
func _our_popup():
	if _menu_mode == "fallback":
		return _popup
	return _bar.get_node(MODS_BUTTON).get_popup()


func _items(popup):
	var found = []
	for i in range(popup.get_item_count()):
		found.append(popup.get_item_text(i))
	return found


func _register_test_manager():
	var state = OS.get_environment("CARTOUCHE_STATE_DIR")
	var file = File.new()
	if file.open(state + "/manager-path.txt", File.WRITE) == OK:
		file.store_string(state + "/cartouche-manager.exe")
		file.close()


# A stand-in for Wonderdraft's main menu: its own items (with IDs), Exit last.
func _make_editor_menu():
	_editor = Node.new()
	_editor.name = "Editor"
	get_tree().get_root().add_child(_editor)
	var parent = _editor
	for segment in ["VBoxContainer", "Menu_Bar", "HBoxContainer"]:
		var node = Control.new()
		node.name = segment
		parent.add_child(node)
		parent = node
	_bar = parent
	var button = MenuButton.new()
	button.name = "MenuButton"
	button.flat = true
	parent.add_child(button)
	_popup = button.get_popup()
	_popup.add_item("New Map", 7)
	_popup.add_item("Exit", EXIT_ID)
	if _menu_mode != "fallback":
		var new_button = Button.new()
		new_button.name = "New_Button"
		new_button.text = "New"
		parent.add_child(new_button)


# Wonderdraft's Menu keeps its items, text, index and ID. Ours are on the
# Mods button right after Menu, once; only the fallback puts them after Exit.
func _check_menu():
	if _menu_mode == "fallback":
		return _check_fallback_menu()
	var problems = []
	if _items(_popup) != ["New Map", "Exit"] or _popup.get_item_id(EXIT_INDEX) != EXIT_ID:
		problems.append("Wonderdraft's Menu changed: %s" % str(_items(_popup)))
	var count = 0
	for child in _bar.get_children():
		if child.name.begins_with(MODS_BUTTON):
			count += 1
	if count != 1 or not _bar.has_node(MODS_BUTTON):
		problems.append("expected one Mods button, found %d" % count)
	else:
		var mods = _bar.get_node(MODS_BUTTON)
		if not (mods is MenuButton) or mods.get_index() != 1 or mods.text != "Mods":
			problems.append("the Mods button is not a MenuButton named Mods right after Menu")
		var ours = mods.get_popup()
		if get_node("/root/Cartouche")._mods_popup() != ours:
			problems.append("the loader's _mods_popup() is not the Mods button's popup")
		ours.emit_signal("about_to_show")
		var items = _items(ours)
		if items.size() < 2 or items[0] != MANAGE_LABEL or items[1] != RESTART_LABEL:
			problems.append("Mods popup starts %s" % str(items))
		if _menu_mode == "status":
			var at = items.find("Loaded: Fixture: good 0.1.0")
			if at < 0 or not ours.is_item_disabled(at) or not ours.is_item_separator(at - 1):
				problems.append("no disabled status line after a separator: %s" % str(items))
		if _menu_mode == "paused":
			var paused = items.find(PAUSED_LINE)
			if paused < 0 or not ours.is_item_disabled(paused) or not ours.is_item_separator(paused - 1):
				problems.append("no disabled paused line after a separator: %s" % str(items))
		if _menu_mode == "icons":
			var good = items.find("Loaded: Fixture: iconed 0.1.0")
			var bad = items.find("Loaded: Fixture: icon bad 0.1.0")
			if good < 0 or bad < 0:
				problems.append("no status lines for the icon mods: %s" % str(items))
			else:
				var icon = ours.get_item_icon(good)
				if icon == null or icon.get_width() != 20 or icon.get_height() != 10:
					problems.append("the iconed line's icon is %s" % str(icon))
				if ours.get_item_icon(bad) != null:
					problems.append("the icon-bad line has an icon")
	if problems.size() > 0:
		printerr("fixture: " + PoolStringArray(problems).join("; "))
		return false
	if _menu_mode == "icons":
		print("fixture: Mods menu shows mod icons")
	if _menu_mode == "status":
		print("fixture: Mods menu shows the mod's status")
	if _menu_mode == "paused":
		print("fixture: Mods menu says mods are paused")
	return true


# No New_Button: the Mods button cannot copy it, so today's items go after
# Exit once, after a separator, with IDs 7701 and 7702.
func _check_fallback_menu():
	var expected = ["New Map", "Exit", "", MANAGE_LABEL, RESTART_LABEL]
	var ok = _items(_popup) == expected and not _bar.has_node(MODS_BUTTON)
	ok = ok and _popup.get_item_id(EXIT_INDEX) == EXIT_ID and _popup.is_item_separator(2)
	ok = ok and _popup.get_item_id(3) == 7701 and _popup.get_item_id(4) == 7702
	if not ok:
		printerr("fixture: fallback expected %s, found %s" % [str(expected), str(_items(_popup))])
		return false
	return true


# The dock (CARTOUCHE_FIXTURE_DOCK): a fake editor Control with a Theme and a
# Map_Container. The dock is the loader's, outside /root/Editor, so a reload
# frees none of it; it follows the map's rectangle and the editor's theme.
func _test_dock():
	if OS.get_environment("CARTOUCHE_FIXTURE_DOCK") == "panel":
		_test_panels()
		return
	var loader = get_node("/root/Cartouche")
	if _frames == 1:
		_make_dock_editor()
		var content = loader._dock.add_tool("t", "Test", null)
		_dock_label = Label.new()
		_dock_label.text = "inside"
		content.add_child(_dock_label)
		loader._dock.open("t")
		_dock_step = 1
		_dock_at = OS.get_ticks_msec()
		return
	# Each step waits over two of the loader's 0.5 s ticks.
	if _dock_step == 0 or OS.get_ticks_msec() - _dock_at < DOCK_WAIT_MS:
		return
	_dock_at = OS.get_ticks_msec()
	_dock_step += 1
	if _dock_step == 2:
		if _dock_problems(500):
			return
		loader._show_manager_message("themed?")
		_map().rect_size = Vector2(800, 300)
	elif _dock_step == 3:
		var dialog = get_node("/root/Cartouche/CartoucheMessages").get_child(0)
		if dialog.theme != _theme:
			_dock_fail("the message dialog does not take the editor's theme")
			return
		dialog.hide()
		if _dock_problems(300):
			return
		_editor.queue_free()
		_editor = null
	elif _dock_step == 4:
		_make_dock_editor()
		_map().rect_size = Vector2(800, 300)
	elif _dock_step == 5:
		if _dock_problems(300):
			return
		# One of the editor's own popups, opened over the dock (as a menu or
		# a dropdown reaching the map's edge would be): it must be drawn on
		# top of the dock, not under it.
		var popup = PopupPanel.new()
		var red = ColorRect.new()
		red.color = Color(1, 0, 0)
		red.rect_min_size = Vector2(100, 100)
		popup.add_child(red)
		_editor.add_child(popup)
		popup.popup(Rect2(210, 60, 100, 100))
	elif _dock_step == 6:
		var image = get_viewport().get_texture().get_data()
		image.flip_y()
		image.lock()
		var seen = image.get_pixel(260, 110)
		image.unlock()
		if seen.r < 0.9 or seen.g > 0.1 or seen.b > 0.1:
			_dock_fail("the dock is drawn over the editor's popup (pixel %s)" % str(seen))
			return
		_editor.queue_free()
		_editor = null
	elif _dock_step == 7:
		var dock = loader._dock
		if dock.is_inside_tree() and dock.is_visible_in_tree():
			_dock_fail("the dock is still shown with no editor")
			return
		# Wonderdraft's start screen: an editor with its splash showing and
		# no map open.
		_make_dock_editor()
		var splash = Control.new()
		splash.name = "SplashContainer"
		_editor.add_child(splash)
	elif _dock_step == 8:
		var dock = loader._dock
		if dock.is_visible_in_tree():
			_dock_fail("the dock is shown over the start screen")
			return
		# The close button is the skin's close icon, not a character the
		# skin's font may lack.
		if dock._close.text != "" or dock._close.icon == null:
			_dock_fail("the close button is text %s, icon %s" % [dock._close.text, str(dock._close.icon)])
			return
		_editor.get_node("SplashContainer").hide()
	elif _dock_step == 9:
		if not loader._dock.is_visible_in_tree():
			_dock_fail("the dock stays hidden after the start screen")
			return
		print("fixture: dock survived reload")
		get_tree().quit()


func _dock_fail(problem):
	printerr("fixture: " + problem)
	_dock_step = 0
	get_tree().quit()


func _map():
	return _editor.get_node("VBoxContainer/HBoxContainer/Map_Container")


func _make_dock_editor():
	_editor = Control.new()
	_editor.name = "Editor"
	_theme = Theme.new()
	_theme.set_color("font_color", "Label", Color(0.9, 0.2, 0.1))
	_editor.theme = _theme
	get_tree().get_root().add_child(_editor)
	var vbox = Control.new()
	vbox.name = "VBoxContainer"
	_editor.add_child(vbox)
	var parent = vbox
	for segment in ["Menu_Bar", "HBoxContainer"]:
		var node = Control.new()
		node.name = segment
		parent.add_child(node)
		parent = node
	_bar = parent
	var menu = MenuButton.new()
	menu.name = "MenuButton"
	_bar.add_child(menu)
	var new_button = Button.new()
	new_button.name = "New_Button"
	_bar.add_child(new_button)
	parent = vbox
	for segment in ["HBoxContainer", "Map_Container"]:
		var node = Control.new()
		node.name = segment
		parent.add_child(node)
		parent = node
	parent.rect_position = Vector2(200, 40)
	parent.rect_size = Vector2(800, 500)


# Prints the problems and stops the dock checks; returns true if any.
func _dock_problems(height):
	var loader = get_node("/root/Cartouche")
	var problems = []
	# The dock is the editor's last child while there is an editor (so the
	# editor's popups draw over it), and is taken out before a reload frees it.
	if not _editor.has_node("Cartouche_Dock"):
		problems.append("no /root/Editor/Cartouche_Dock")
	else:
		var dock = _editor.get_node("Cartouche_Dock")
		if dock != loader._dock:
			problems.append("/root/Editor/Cartouche_Dock is not the loader's dock")
		if dock.get_index() != _editor.get_child_count() - 1:
			problems.append("the dock is not the editor's last child")
		if not dock.visible:
			problems.append("the dock is hidden")
		if dock.theme != _theme:
			problems.append("the dock does not take the editor's theme")
		if dock.rect_global_position != Vector2(200, 40) or dock.rect_size.y != height:
			problems.append("dock rect %s, map height %d" % [str(dock.get_global_rect()), height])
		if loader._dock.open_key() != "t":
			problems.append("the panel is not open: %s" % loader._dock.open_key())
		if _dock_label == null or not weakref(_dock_label).get_ref() or not dock.is_a_parent_of(_dock_label):
			problems.append("the mod's label is not in the dock")
		elif not _dock_label.is_visible_in_tree():
			problems.append("the mod's label is hidden")
	if problems.size() > 0:
		_dock_fail(PoolStringArray(problems).join("; "))
		return true
	return false


# Mod panels (CARTOUCHE_FIXTURE_DOCK=panel, mods panel and panel-other): two
# tools in the dock, both in the Mods menu between separators; choosing one
# opens it, and it stays open, with its controls, across an editor reload.
const PANEL_KEY = "panel/settings"


func _test_panels():
	var loader = get_node("/root/Cartouche")
	if _frames == 1:
		_make_dock_editor()
		_dock_step = 1
		_dock_at = OS.get_ticks_msec()
		return
	if _dock_step == 0 or OS.get_ticks_msec() - _dock_at < DOCK_WAIT_MS:
		return
	_dock_at = OS.get_ticks_msec()
	_dock_step += 1
	if _dock_step == 2:
		var problems = []
		for key in [PANEL_KEY, "panel-other/settings"]:
			if not loader._dock.has_tool(key):
				problems.append("no tool " + key)
		if not loader._dock.visible:
			problems.append("the dock is hidden")
		var popup = loader._mods_popup()
		if popup == null:
			problems.append("no Mods popup")
		else:
			popup.emit_signal("about_to_show")
			var items = _items(popup)
			var at = items.find("Panel Mod")
			var other = items.find("Panel Other")
			if at < 0 or other < 0 or not popup.is_item_separator(at - 1) or not popup.is_item_separator(int(max(at, other)) + 1):
				problems.append("Mods popup panel items: %s" % str(items))
			else:
				_press(popup, "Panel Mod")
				if loader._dock.open_key() != PANEL_KEY:
					problems.append("choosing Panel Mod opened %s" % loader._dock.open_key())
		if problems.size() > 0:
			_dock_fail(PoolStringArray(problems).join("; "))
			return
		_dock_label = loader._dock._tools[PANEL_KEY]["content"].get_child(0)
		_editor.queue_free()
		_editor = null
	elif _dock_step == 3:
		_make_dock_editor()
	elif _dock_step == 4:
		var problems = []
		if loader._dock.open_key() != PANEL_KEY:
			problems.append("the panel closed on reload: %s" % loader._dock.open_key())
		if not weakref(_dock_label).get_ref() or not _dock_label.is_visible_in_tree():
			problems.append("the panel's first control is gone or hidden after reload")
		if loader._dock.theme != _theme:
			problems.append("the dock kept the old theme")
		if problems.size() > 0:
			_dock_fail(PoolStringArray(problems).join("; "))
			return
		print("fixture: mod panels work")
		get_tree().quit()


# As a user would: turn the panel mod's check button over and set its slider
# to 7. Each change is saved to <data>/panel/cartouche-panel.json.
func _change_panel_values():
	var content = get_node("/root/Cartouche")._dock._tools["panel/settings"]["content"]
	for control in content.get_children():
		if control is CheckButton:
			# Godot 3.0's set_pressed sends no toggled; a click does both.
			control.pressed = not control.pressed
			control.emit_signal("toggled", control.pressed)
		elif control is HSlider:
			control.value = 7
	print("fixture: changed panel values")

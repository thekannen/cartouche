extends Node

# Cartouche: the autoload `Cartouche` that override.cfg names.
# Unofficial. Godot 3.0 GDScript (spec §6).
#
# _ready: log, compute the install fingerprint (§5), look up the version
# setting keys, read plan.json, and start nothing unless the plan's
# fingerprint matches. Then one deferred _start_mod per planned mod, each
# checking the entry path and the mod hash (§9) before loading, and a last
# deferred _finish that writes last_run.json.
#
# Isolation (verified in stock Godot 3.0.6, fixture case `isolation`,
# 2026-11-30; see spec §6 "Spike result"): a runtime error in a mod's
# _cartouche_init or _ready ends only that mod function. That _finish still
# runs after a call the engine aborts is untested (no abort seen in 3.0.6).

const LOADER_VERSION = "1.2.0"
const PLAN_FORMAT = 1
const STATE_DIR_ENV = "CARTOUCHE_STATE_DIR"
const DEV_STATE_ENV = "CARTOUCHE_DEV_STATE_DIR"
const STATE_DIRECTORY = ".cartouche"
const LOG_FILE = "loader.log"
const PLAN_FILE = "plan.json"
const LAST_RUN_FILE = "last_run.json"
const MANAGER_PATH_FILE = "manager-path.txt"
# Runs a program with a choice of architecture on macOS (see _start).
const MAC_ARCH = "/usr/bin/arch"
const MENU_PATH = "/root/Editor/VBoxContainer/Menu_Bar/HBoxContainer/MenuButton"
const MODS_BUTTON = "Cartouche_Mods_Button"
const DOCK_NAME = "Cartouche_Dock"
const EDITOR_PATH = "/root/Editor"
const MAP_PATH = "/root/Editor/VBoxContainer/HBoxContainer/Map_Container"
const CONTEXT_PATH = "/root/Editor/VBoxContainer/HBoxContainer/Contextual_Panel"
# Wonderdraft's start screen: visible while no map is open.
const SPLASH_PATH = "/root/Editor/SplashContainer"
const PANEL_WIDTH = 260
const PANEL_VALUES_FILE = "cartouche-panel.json"
const MENU_LABEL = "Manage Mods…"
const RESTART_LABEL = "Restart Wonderdraft to Apply"
# Shown when plan.json is for another Wonderdraft (it was updated): opening
# the manager writes a new plan, and a restart starts the mods again.
const PAUSED_LINE = "Mods paused: Wonderdraft changed. Open Manage Mods…, then Restart to Apply."
# Our items' IDs: high, so they cannot collide with an explicit Wonderdraft ID.
const MENU_ID = 7701
const RESTART_ID = 7702
# Mod panel items in the Mods menu: PANEL_ID_BASE + their index.
const PANEL_ID_BASE = 7710
const STATUS_ID = 7799
# Icons read from a path are scaled so their longer side is this many pixels,
# to sit with Wonderdraft's own toolbar and menu icons.
const ICON_SIZE = 20
const ICON_MAX_BYTES = 262144  # 256 KB, as the manager
const INIT_METHOD = "_cartouche_init"
# The fixed list §5 asked for, looked up one key at a time, never listed.
# Untested whether Wonderdraft sets any of them (Task 10). Stock 3.0.6 sets
# none (verified, fixture case `fingerprint-match`, 2026-11-30).
const VERSION_KEYS = [
	"application/config/version",
	"application/version",
	"application/config/app_version",
	"global/version",
]
const ID_CHARS = "abcdefghijklmnopqrstuvwxyz0123456789-"
# Godot 3.0's Directory cannot tell a junction or symlink from a folder or
# file (verified in stock 3.0.6, 2026-11-30), so a link back up the tree
# would list forever. These caps stop that.
const MAX_DEPTH = 16
const MAX_FILES = 5000

var _state = ""
var _plan = {}
var _mods = []  # plan entries, in plan order
var _results = []  # per mod: {"id", "outcome", "detail"}
var _logged = []  # per mod: whether its log line is written
var _fingerprint = {}
var _plan_matched = false
var _version_setting = null
var _manager_dialog = null
var _restart_ticket = ""
var _restart_deadline = 0
var _development_run = false
var _metas = {}  # mod id -> {"name", "icon"} from its mod.json (_mod_meta)
var _icons = {}  # mod id -> its mod.json icon as a Texture, or null (_mod_icon)
var _dock = null  # CartoucheDock: mod panels, kept outside /root/Editor
var _overlay_layer = null  # CanvasLayer for messages (_overlay)
var _instances = {}  # mod node instance id -> {"id", "mod_dir", "data_dir", "index"}
var _panels = {}  # "<mod id>/<panel id>" -> CartouchePanel
var _panel_order = []  # panel keys, in the order made
var _panel_values = {}  # mod id -> {"<panel id>": {"<control id>": value}}
# Mod ids whose values file could not be read or set aside: not written.
var _panel_no_save = {}


func _ready():
	var development_state = OS.get_environment(DEV_STATE_ENV).replace("\\", "/")
	_development_run = development_state.is_abs_path()
	_state = development_state if _development_run else _state_directory()
	Directory.new().make_dir_recursive(_state)
	_dock = CartoucheDock.new()
	_dock.name = DOCK_NAME
	var menu_timer = Timer.new()
	menu_timer.wait_time = 0.5
	menu_timer.connect("timeout", self, "_install_manager_menu")
	add_child(menu_timer)
	menu_timer.start()
	_info("loader %s, engine %s, executable %s" % [LOADER_VERSION, _engine_string(), OS.get_executable_path()])
	_fingerprint = _compute_fingerprint()
	_version_setting = _find_version_setting()
	if _version_setting == null:
		_info("no version source found")
	else:
		_info("version source %s = %s" % [_version_setting["key"], _version_setting["value"]])
	var plan = _read_plan()
	if plan == null:
		_write_last_run()
		return
	_plan = plan
	_plan_matched = _plan.has("fingerprint") and _same_fingerprint(_plan["fingerprint"], _fingerprint)
	if not _plan_matched:
		_info("plan is for another Wonderdraft install or version; starting no mods")
		_write_last_run()
		return
	var mods = _dget(_plan, "mods", [])
	if typeof(mods) != TYPE_ARRAY:
		_info("plan.json: mods is not a list; starting nothing")
		mods = []
	for i in range(mods.size()):
		var entry = mods[i]
		if typeof(entry) != TYPE_DICTIONARY:
			entry = {}
		_mods.append(entry)
		_results.append({"id": str(_dget(entry, "id", "")), "outcome": "failed: not started", "detail": ""})
		_logged.append(false)
	# One deferred call per mod, so each runs on its own from the message
	# queue, then one more to write last_run.json.
	for i in range(_mods.size()):
		call_deferred("_start_mod", i)
	call_deferred("_finish")


# The editor can build its menu after the autoload starts, and builds it
# again whenever it reloads its scene (opening a map does). Cartouche's items
# go on a Mods button of its own right after Menu, so Wonderdraft's Menu,
# which it reads by index, is never touched. Without New_Button to copy the
# look from, they go after Exit instead, as before (the fallback).
func _install_manager_menu():
	_check_restart()
	_fit_dock()
	if not has_node(MENU_PATH):
		return
	var button = get_node(MENU_PATH)
	if not (button is MenuButton):
		return
	var bar = button.get_parent()
	if bar.has_node(MODS_BUTTON):
		return
	if bar.has_node("New_Button") and bar.get_node("New_Button") is Button:
		_add_mods_button(bar, button, bar.get_node("New_Button"))
	else:
		_add_fallback_items(button.get_popup())


# The Mods button's popup, or null (no editor, or the fallback is in use).
func _mods_popup():
	var path = MENU_PATH.get_base_dir() + "/" + MODS_BUTTON
	if not has_node(path):
		return null
	return get_node(path).get_popup()


func _add_mods_button(bar, menu, look):
	var mods = MenuButton.new()
	mods.name = MODS_BUTTON
	mods.text = "Mods"
	mods.flat = menu.flat
	mods.focus_mode = look.focus_mode
	mods.size_flags_vertical = look.size_flags_vertical
	bar.add_child(mods)
	bar.move_child(mods, menu.get_index() + 1)
	var popup = mods.get_popup()
	popup.connect("about_to_show", self, "_fill_mods_popup", [popup])
	popup.connect("id_pressed", self, "_on_mods_menu")
	_fill_mods_popup(popup)


# Rebuilt each time it opens, so the status lines are current.
func _fill_mods_popup(popup):
	popup.clear()
	popup.add_item(MENU_LABEL, MENU_ID)
	popup.add_item(RESTART_LABEL, RESTART_ID)
	_add_panel_items(popup)
	if not _plan.empty() and not _plan_matched:
		popup.add_separator()
		popup.add_item(PAUSED_LINE, STATUS_ID)
		popup.set_item_disabled(popup.get_item_count() - 1, true)
	if _results.size() > 0:
		popup.add_separator()
		for result in _results:
			var icon = _mod_icon(str(result["id"]))
			if icon != null:
				popup.add_icon_item(icon, _status_line(result), STATUS_ID)
			else:
				popup.add_item(_status_line(result), STATUS_ID)
			popup.set_item_disabled(popup.get_item_count() - 1, true)


# One item per shown mod panel (icon and name), after a separator. Its id is
# PANEL_ID_BASE + the panel's place in _panel_order.
func _add_panel_items(popup):
	var first = true
	for index in range(_panel_order.size()):
		var key = _panel_order[index]
		if PANEL_ID_BASE + index >= STATUS_ID or not _panel_shown(key):
			continue
		if first:
			popup.add_separator()
			first = false
		var panel = _panels[key]
		if panel.icon != null:
			popup.add_icon_item(panel.icon, panel.title, PANEL_ID_BASE + index)
		else:
			popup.add_item(panel.title, PANEL_ID_BASE + index)


# "Loaded: Name 1.0", "Not loaded: Name (reason)", "Failed to load: Name (reason)".
func _status_line(result):
	var id = result["id"]
	var name = _mod_name(id)
	var outcome = str(result["outcome"])
	var version = ""
	for entry in _mods:
		if str(_dget(entry, "id", "")) == id:
			version = str(_dget(entry, "version", ""))
	if outcome == "started":
		return ("Loaded: %s %s" % [name, version]).strip_edges()
	if outcome == "forced":
		return ("Loaded (forced): %s %s" % [name, version]).strip_edges()
	if outcome.begins_with("skipped: "):
		return "Not loaded: %s (%s)" % [name, outcome.substr(9, outcome.length())]
	if outcome.begins_with("failed: "):
		return "Failed to load: %s (%s)" % [name, outcome.substr(8, outcome.length())]
	return "%s: %s" % [name, outcome]


# A mod's name from its mod.json, else its id.
func _mod_name(id):
	return _mod_meta(id)["name"]


# {"name", "icon"} from a mod's mod.json, read once per id: the name, else
# the id; the icon path, else "".
func _mod_meta(id):
	if _metas.has(id):
		return _metas[id]
	var meta = {"name": id, "icon": ""}
	var file = File.new()
	if _valid_id(id) and file.open(_state + "/mods/" + id + "/mod.json", File.READ) == OK:
		var parsed = JSON.parse(file.get_as_text())
		file.close()
		if parsed.error == OK and typeof(parsed.result) == TYPE_DICTIONARY:
			var found = _dget(parsed.result, "name", "")
			if typeof(found) == TYPE_STRING and found != "":
				meta["name"] = found
			var icon = _dget(parsed.result, "icon", "")
			if typeof(icon) == TYPE_STRING:
				meta["icon"] = icon
	_metas[id] = meta
	return meta


# A mod's mod.json icon as a Texture, or null, read once per id. A bad icon
# is one loader.log line; the mod goes on without it.
func _mod_icon(id):
	if _icons.has(id):
		return _icons[id]
	var texture = null
	var path = _mod_meta(id)["icon"]
	if path != "":
		texture = _panel_icon({"mod_dir": _state + "/mods/" + id}, path)
		if typeof(texture) == TYPE_STRING:
			_append_log("icon\t%s\t%s" % [id, texture])
			texture = null
	_icons[id] = texture
	return texture


func _add_fallback_items(popup):
	var has_exit = false
	for i in range(popup.get_item_count()):
		var label = popup.get_item_text(i)
		if label == MENU_LABEL:
			return
		if label == "Exit":
			has_exit = true
	# Wait until Wonderdraft has built its own items (Exit is the last one).
	if not has_exit:
		return
	if not popup.is_connected("index_pressed", self, "_on_manager_menu"):
		popup.connect("index_pressed", self, "_on_manager_menu", [popup])
	# Wonderdraft's own items keep their text, index and ID; ours go after
	# them and are told apart by label in _on_manager_menu.
	popup.add_separator()
	popup.add_item(MENU_LABEL, MENU_ID)
	popup.add_item(RESTART_LABEL, RESTART_ID)


func _on_mods_menu(id):
	if id == MENU_ID:
		_open_manager()
	elif id == RESTART_ID:
		_request_restart()
	elif id >= PANEL_ID_BASE and id < STATUS_ID:
		_on_panel_item(id - PANEL_ID_BASE)


func _on_panel_item(index):
	if index >= 0 and index < _panel_order.size():
		_dock.toggle(_panel_order[index])


# A panel shows only if its mod started (or was forced). A mod whose start
# was cut short keeps "failed: did not finish", so its panels stay hidden.
func _panel_shown(key):
	var outcome = str(_results[_panels[key].mod_index]["outcome"])
	return outcome == "started" or outcome == "forced"


# --- the panel API (for mods) ------------------------------------------------

# Cartouche.CreateModTool(self, "settings", "My Mod", "icons/panel.png"):
# a panel in the mod dock, and an item in the Mods menu. `mod` is the mod's
# own node; `icon` is a Texture, a path inside the mod's folder, or null.
# The same mod and id give the same panel back. Bad arguments: one
# loader.log line and null.
func CreateModTool(mod, id, name, icon):
	if typeof(mod) != TYPE_OBJECT or not _instances.has(mod.get_instance_id()):
		return _panel_refused("?", "the first argument is not a running mod's node")
	var info = _instances[mod.get_instance_id()]
	if typeof(id) != TYPE_STRING or not _valid_panel_id(id):
		return _panel_refused(info["id"], "panel id %s is not letters, digits, - or _" % str(id))
	var key = info["id"] + "/" + id
	if _panels.has(key):
		return _panels[key]
	var texture = null
	if typeof(icon) == TYPE_NIL:
		texture = _mod_icon(info["id"])
	else:
		texture = _panel_icon(info, icon)
	if typeof(texture) == TYPE_STRING:
		return _panel_refused(info["id"], texture)
	var title = str(name).strip_edges()
	if title == "":
		title = id
	var content = _dock.add_tool(key, title, texture)
	var panel = CartouchePanel.new(self, info, content, title, texture)
	panel.panel_id = id
	_panels[key] = panel
	_panel_order.append(key)
	return panel


# 1 to 40 of letters, digits, `-` and `_`: the panel's key is "<mod>/<id>".
func _valid_panel_id(id):
	if id.length() < 1 or id.length() > 40:
		return false
	for k in range(id.length()):
		var c = id.substr(k, 1)
		if not (c == "-" or c == "_" or (c >= "a" and c <= "z") or (c >= "A" and c <= "Z") or (c >= "0" and c <= "9")):
			return false
	return true


# A Texture, null (no icon), or the ImageTexture of a PNG inside the mod's
# folder, read with Image.load (Godot 3.0 cannot load() a file from outside
# its pack). Anything else: a String saying why not.
func _panel_icon(info, icon):
	if typeof(icon) == TYPE_NIL:
		return null
	if typeof(icon) == TYPE_OBJECT and icon is Texture:
		return icon
	if typeof(icon) != TYPE_STRING:
		return "the icon is not a Texture or a path"
	if icon.find("://") != -1 or icon.is_abs_path() or icon.find(":") != -1:
		return "icon %s is not a path inside the mod's folder" % icon
	var path = info["mod_dir"] + "/" + icon
	if not _inside(path, info["mod_dir"]):
		return "icon %s is not a path inside the mod's folder" % icon
	if not File.new().file_exists(path):
		return "icon %s not found" % icon
	# The manager's cap (cartouche-core manifest::ICON_MAX_BYTES): both show
	# the same icons, and a huge file is never decoded.
	var sized = File.new()
	if sized.open(path, File.READ) != OK:
		return "icon %s not found" % icon
	var length = sized.get_len()
	sized.close()
	if length > ICON_MAX_BYTES:
		return "icon %s is larger than 256 KB" % icon
	var image = Image.new()
	if image.load(path) != OK:
		return "icon %s is not an image Godot can read" % icon
	var width = image.get_width()
	var height = image.get_height()
	var longest = max(width, height)
	if longest > 0 and longest != ICON_SIZE:
		image.resize(int(max(1, round(width * ICON_SIZE / float(longest)))),
				int(max(1, round(height * ICON_SIZE / float(longest)))))
	var texture = ImageTexture.new()
	texture.create_from_image(image)
	return texture


# A mod's remembered values, read once from <data_dir>/cartouche-panel.json:
# {"format": 1, "values": {"<panel id>": {"<control id>": value}}}. If only
# the .tmp of a save cut off before its rename is there, that is read (it was
# written whole before the old file went). A file of another shape is kept
# as cartouche-panel.json.bad and the panels start from their defaults; one
# that cannot be opened, or set aside, is never written over this session.
# Each case is one log line.
func _panel_values_of(info):
	var id = info["id"]
	if _panel_values.has(id):
		return _panel_values[id]
	var values = {}
	var path = info["data_dir"] + "/" + PANEL_VALUES_FILE
	var f = File.new()
	var source = path
	if not f.file_exists(path) and f.file_exists(path + ".tmp"):
		source = path + ".tmp"
	if f.file_exists(source):
		if f.open(source, File.READ) != OK:
			_panel_no_save[id] = true
			_append_log("panel	%s	cannot read %s; panels start from their defaults and are not saved this session" % [id, source])
		else:
			var parsed = JSON.parse(f.get_as_text())
			f.close()
			var ok = parsed.error == OK and typeof(parsed.result) == TYPE_DICTIONARY
			if ok and _is_number(_dget(parsed.result, "format", null)) and int(parsed.result["format"]) == 1 and typeof(_dget(parsed.result, "values", null)) == TYPE_DICTIONARY:
				values = parsed.result["values"]
			else:
				var dirs = Directory.new()
				var bad = path + ".bad"
				if dirs.file_exists(bad):
					dirs.remove(bad)
				if dirs.rename(source, bad) == OK:
					_append_log("panel	%s	%s is not readable; kept as %s.bad, panels start from their defaults" % [id, PANEL_VALUES_FILE, PANEL_VALUES_FILE])
				else:
					_panel_no_save[id] = true
					_append_log("panel	%s	%s is not readable; panels start from their defaults and are not saved this session" % [id, PANEL_VALUES_FILE])
	_panel_values[id] = values
	return values


# Writes the mod's whole values file: to a .tmp file first, then put in
# place, so a cut-off write never leaves a half file under the real name.
# A failed write leaves the old file as it was.
func _save_panel_values(info):
	var values = _panel_values_of(info)
	if _panel_no_save.has(info["id"]):
		return
	var path = info["data_dir"] + "/" + PANEL_VALUES_FILE
	var tmp = path + ".tmp"
	var f = File.new()
	if f.open(tmp, File.WRITE) != OK:
		_append_log("panel	%s	cannot write %s" % [info["id"], tmp])
		return
	f.store_string(to_json({"format": 1, "values": values}))
	var failed = f.get_error() != OK
	f.close()
	var dirs = Directory.new()
	if failed:
		dirs.remove(tmp)
		_append_log("panel	%s	cannot write %s" % [info["id"], tmp])
		return
	# Godot's rename does not replace a file on Windows: remove it first.
	if dirs.file_exists(path):
		dirs.remove(path)
	if dirs.rename(tmp, path) != OK:
		_append_log("panel	%s	cannot save %s" % [info["id"], path])


func _panel_refused(who, why):
	_append_log("panel\t%s\trefused: %s" % [who, why])
	return null


func _on_manager_menu(index, popup):
	# Every index reaches this handler; act only on our own two labels.
	var label = popup.get_item_text(index)
	if label == RESTART_LABEL:
		_request_restart()
	elif label == MENU_LABEL:
		_open_manager()


func _open_manager():
	var path = _manager_path()
	if path == "":
		_show_manager_message("Open Cartouche " + _from_system() + " once to register or update its location.")
		return
	if _start(path, []) > 0:
		_info("started Cartouche manager")
	else:
		_show_manager_message("Cartouche could not start. Open it " + _from_system() + " to check that it runs.")


func _manager_path():
	var file = File.new()
	if file.open(_state_directory() + "/" + MANAGER_PATH_FILE, File.READ) != OK:
		return ""
	var path = file.get_as_text().strip_edges().replace("\\", "/")
	file.close()
	if not path.is_abs_path() or path.get_file().to_lower() != "cartouche-manager" + _exe_suffix() or not file.file_exists(path):
		return ""
	return path


# Starts one of Cartouche's programs without waiting; returns its process id
# (0 or less on failure). Wonderdraft for macOS is Intel-only, and a program
# it starts runs as Intel too, under Rosetta, even when it also has native
# code: macOS warns that such an app will not open in a later release.
# /usr/bin/arch picks the Apple Silicon code first and falls back to Intel,
# so this works on both kinds of Mac (verified live on macOS, 2026-12-12).
func _start(path, args):
	if OS.get_name() == "OSX" and File.new().file_exists(MAC_ARCH):
		return OS.execute(MAC_ARCH, ["-arm64", "-x86_64", path] + args, false)
	return OS.execute(path, args, false)


# ".exe" on Windows; macOS and Linux programs have no extension.
func _exe_suffix():
	if OS.get_name() == "Windows":
		return ".exe"
	return ""


# Where the owner opens programs, for messages.
func _from_system():
	if OS.get_name() == "Windows":
		return "from Windows"
	if OS.get_name() == "OSX":
		return "from Applications"
	return "from your applications"


func _can_restart():
	if not has_node("/root/global"):
		return false
	var host = get_node("/root/global")
	if not host.has_method("handle_quit") or not host.has_method("is_busy") or host.is_busy():
		return false
	# get() gives null both when no map is open and when the property does not
	# exist (a renamed one in a future Wonderdraft). Refuse the second: we
	# could not tell whether the map has unsaved changes.
	if not _has_property(host, "is_modified"):
		return false
	# No map open leaves is_modified null, which Godot 3.0 never equals false:
	# refuse only a map that is modified.
	var modified = host.get("is_modified") # gd30-ok: Object.get
	return typeof(modified) != TYPE_BOOL or not modified


# One object's own property list (bounded; script variables included).
func _has_property(object, property):
	for entry in object.get_property_list():
		if entry["name"] == property:
			return true
	return false


func _request_restart():
	if _development_run:
		_show_manager_message("Close Wonderdraft and choose Run in Wonderdraft in Cartouche to refresh the development snapshot.")
		return
	if _restart_ticket != "":
		return
	if not _can_restart():
		_show_manager_message("Save any changes and wait for background work to finish, then try restarting again.")
		return
	var manager_path = _manager_path()
	if manager_path == "":
		_show_manager_message("Open Cartouche " + _from_system() + " once to register its location.")
		return
	var helper = manager_path.get_base_dir() + "/cartouche" + _exe_suffix()
	if not File.new().file_exists(helper):
		_show_manager_message("Cartouche's restart helper is missing. Keep cartouche" + _exe_suffix() + " beside the manager.")
		return
	var pid = str(OS.get_process_id())
	var nonce = str(OS.get_ticks_msec())
	if _start(helper, ["restart-after-exit", pid, nonce]) <= 0:
		_show_manager_message("Cartouche could not start the restart helper.")
		return
	_restart_ticket = _state + "/restart-" + pid + "-" + nonce + ".ready"
	_restart_deadline = OS.get_ticks_msec() + 5000


func _check_restart():
	if _restart_ticket == "":
		return
	if File.new().file_exists(_restart_ticket):
		var ticket = _restart_ticket
		_restart_ticket = ""
		if not _can_restart():
			Directory.new().remove(ticket)
			_show_manager_message("Wonderdraft has unsaved changes or background work. Save and try again.")
			return
		var go = ticket.get_basename() + ".go"
		if Directory.new().rename(ticket, go) != OK:
			_show_manager_message("Cartouche could not confirm the restart. Wonderdraft is still open.")
			return
		get_node("/root/global").handle_quit()
	elif OS.get_ticks_msec() > _restart_deadline:
		_restart_ticket = ""
		_show_manager_message("Cartouche could not prepare the restart. Wonderdraft is still open.")


# The loader's own layer for messages, above the editor and kept across its
# reloads. Made once.
func _overlay():
	if _overlay_layer == null:
		_overlay_layer = CanvasLayer.new()
		_overlay_layer.name = "CartoucheMessages"
		_overlay_layer.layer = 100
		add_child(_overlay_layer)
	return _overlay_layer


# The skin Wonderdraft applies: the editor Control's own Theme object (it
# edits it in place), or null with no editor.
func _editor_theme():
	if not has_node(EDITOR_PATH):
		return null
	var editor = get_node(EDITOR_PATH)
	if not (editor is Control):
		return null
	return editor.theme


# The dock is the editor's last child while there is an editor: inside the
# editor's own drawing, so it draws over the map, and under every popup,
# menu and dialog (toplevel in Godot 3.0, drawn after the editor; a dock
# beside the editor would cover them). A reload frees the editor, so the
# dock is taken out when the editor leaves the tree (_on_editor_exited) and
# put into the next editor here, with its panels and their controls intact.
# The editor is a plain Control (not a Container), so a child of its own
# does not change its layout.
func _fit_dock():
	if not has_node(EDITOR_PATH) or not (get_node(EDITOR_PATH) is Control):
		return
	var editor = get_node(EDITOR_PATH)
	if _dock.get_parent() != editor:
		if _dock.get_parent() != null:
			_dock.get_parent().remove_child(_dock)
		editor.add_child(_dock)
		if not editor.is_connected("tree_exited", self, "_on_editor_exited"):
			editor.connect("tree_exited", self, "_on_editor_exited", [editor])
	elif _dock.get_index() != editor.get_child_count() - 1:
		editor.move_child(_dock, editor.get_child_count() - 1)
	if not has_node(MAP_PATH) or not (get_node(MAP_PATH) is Control):
		_dock.hide()
		return
	if has_node(SPLASH_PATH) and get_node(SPLASH_PATH) is CanvasItem and get_node(SPLASH_PATH).visible:
		_dock.hide()
		return
	for key in _panel_order:
		_dock.set_shown(key, _panel_shown(key))
	var width = PANEL_WIDTH
	if has_node(CONTEXT_PATH) and get_node(CONTEXT_PATH) is Control:
		var context = get_node(CONTEXT_PATH)
		if context.visible and context.rect_size.x >= 120:
			width = int(context.rect_size.x)
	_dock.panel_width = width
	_dock.fit(get_node(MAP_PATH).get_global_rect(), _editor_theme())


# The editor is leaving the tree (a reload is about to free it): take the
# dock out first, so it and the mods' controls in it survive.
func _on_editor_exited(editor):
	if _dock.get_parent() == editor:
		editor.remove_child(_dock)


# A dock left out of the tree (no editor at quit) is freed with the loader.
func _notification(what):
	if what == NOTIFICATION_PREDELETE and _dock != null and _dock.get_parent() == null:
		_dock.free()


func _show_manager_message(message):
	if _manager_dialog == null:
		_manager_dialog = AcceptDialog.new()
		_manager_dialog.window_title = "Cartouche"
		_overlay().add_child(_manager_dialog)
	_manager_dialog.theme = _editor_theme()
	_manager_dialog.dialog_text = message
	# Show after the menu popup has closed and processed the current click.
	_manager_dialog.call_deferred("popup_centered")


# Records "failed: did not finish" before anything risky, so a call that a
# mod's error aborts still leaves a truthful record for _finish (untested:
# no such abort was seen in stock 3.0.6).
func _start_mod(i):
	var entry = _mods[i]
	var id = _results[i]["id"]
	_set_outcome(i, "failed: did not finish", "")
	if _development_run:
		_write_last_run()
	if not _valid_id(id):
		_finish_mod(i, "skipped: bad id", id)
		return
	var mod_dir = _state + "/mods/" + id
	var path = str(_dget(entry, "entry", ""))
	if not _inside(path, mod_dir):
		_finish_mod(i, "skipped: entry outside mod folder", path)
		return
	if not File.new().file_exists(path):
		_finish_mod(i, "skipped: entry not found", path)
		return
	_set_outcome(i, "failed: did not finish", "hashing")
	var found = _mod_hash(mod_dir)
	if found["error"] != "":
		_finish_mod(i, "skipped: cannot hash mod folder", found["error"])
		return
	var planned = str(_dget(entry, "hash", ""))
	if found["hash"] != planned:
		_finish_mod(i, "skipped: changed since plan", "plan %s, found %s" % [planned, found["hash"]])
		return
	var script = load(path)
	if script == null or not script.can_instance():
		_finish_mod(i, "skipped: script failed to load", path)
		return
	var instance = script.new()
	if instance == null:
		_finish_mod(i, "skipped: script failed to load", "new() gave null")
		return
	if not (instance is Node):
		if not (instance is Reference):
			instance.free()
		_finish_mod(i, "skipped: not a Node", path)
		return
	# Created only for a mod about to start. The folder is checked as well as
	# the return value, in case make_dir_recursive takes a plain file of that
	# name as "already exists" (untested which of the two caught it in the
	# fixture case data-dir-blocked).
	var data_dir = _state + "/data/" + id
	var dirs = Directory.new()
	var data_dir_existed = dirs.dir_exists(data_dir)
	if dirs.make_dir_recursive(data_dir) != OK or not dirs.dir_exists(data_dir):
		instance.free()
		_finish_mod(i, "skipped: cannot create data folder", data_dir)
		return
	# Known before _cartouche_init, so CreateModTool can tell this mod's node
	# from any other object.
	_instances[instance.get_instance_id()] = {"id": id, "mod_dir": mod_dir, "data_dir": data_dir, "index": i}
	if instance.has_method(INIT_METHOD):
		_set_outcome(i, "failed: did not finish", "in " + INIT_METHOD)
		var result = instance.call(INIT_METHOD, {
			"id": id,
			"version": str(_dget(entry, "version", "")),
			"mod_dir": mod_dir,
			"data_dir": data_dir,
			"wonderdraft_version": _dget(_plan, "wonderdraft_version", null),
			"cartouche": self,
		})
		if typeof(result) == TYPE_BOOL and result == false:
			_instances.erase(instance.get_instance_id())
			instance.free()
			# A declined mod leaves no data folder (spec): remove the one made
			# just now if the mod left it empty (Directory.remove takes only
			# an empty folder).
			if not data_dir_existed:
				dirs.remove(data_dir)
			_finish_mod(i, "failed: startup declined", INIT_METHOD + " returned false")
			return
	instance.name = id
	_set_outcome(i, "failed: did not finish", "in add_child (_ready)")
	add_child(instance)
	var forced = _dget(entry, "forced", false)
	_finish_mod(i, "forced" if typeof(forced) == TYPE_BOOL and forced else "started", "")


func _finish():
	for i in range(_results.size()):
		if not _logged[i]:
			_log_mod(i)
	_write_last_run()
	_info("done: %d mod(s) in the plan" % _results.size())


func _write_last_run():
	var last_run = {
		"format": PLAN_FORMAT,
		"time": OS.get_unix_time(),
		"fingerprint": _fingerprint,
		"plan_matched": _plan_matched,
		"version_setting": _version_setting,
		"mods": _results,
	}
	var f = File.new()
	if f.open(_state + "/" + LAST_RUN_FILE, File.WRITE) != OK:
		_info("cannot write %s" % LAST_RUN_FILE)
		return
	f.store_string(to_json(last_run))
	f.close()


func _info(text):
	_append_log("info\t" + text)


func _set_outcome(i, outcome, detail):
	_results[i]["outcome"] = outcome
	_results[i]["detail"] = detail


func _finish_mod(i, outcome, detail):
	_set_outcome(i, outcome, detail)
	_log_mod(i)
	if _development_run:
		_write_last_run()


func _log_mod(i):
	var entry = _mods[i]
	_append_log("mod\t%s\t%s\t%s\t%s\tunreviewed" % [
		_results[i]["id"],
		str(_dget(entry, "version", "")),
		str(_dget(entry, "hash", "")),
		_results[i]["outcome"],
	])
	_logged[i] = true


# Returns the plan Dictionary, or null after logging why there is none.
# JSON.parse returns a JSONParseResult in 3.0 (verified for good and bad
# plans, fixture cases `isolation` and `bad-plan`, 2026-11-30).
func _read_plan():
	var path = _state + "/" + PLAN_FILE
	var f = File.new()
	if not f.file_exists(path):
		_info("no %s; starting nothing" % PLAN_FILE)
		return null
	if f.open(path, File.READ) != OK:
		_info("cannot read %s; starting nothing" % PLAN_FILE)
		return null
	var text = f.get_as_text()
	f.close()
	var parsed = JSON.parse(text)
	if parsed.error != OK or typeof(parsed.result) != TYPE_DICTIONARY:
		_info("%s is not a JSON object (line %d: %s); starting nothing" % [PLAN_FILE, parsed.error_line, parsed.error_string])
		return null
	var format = _dget(parsed.result, "format", null)
	if not _is_number(format) or int(format) != PLAN_FORMAT:
		_info("%s format is %s, not %d; starting nothing" % [PLAN_FILE, str(format), PLAN_FORMAT])
		return null
	return parsed.result


# --- checks -----------------------------------------------------------------

# Spec §4: ^[a-z0-9][a-z0-9-]{1,39}$. The manager checks it too.
func _valid_id(id):
	if id.length() < 2 or id.length() > 40 or id.begins_with("-"):
		return false
	for k in range(id.length()):
		if ID_CHARS.find(id.substr(k, 1)) == -1:
			return false
	return true


# The entry is under <state>/mods/<id>/, with `/` separators and no `..`
# segment (Windows would also treat a backslash as a separator). On Windows
# the prefix compares without case (`c:` vs `C:`, profile folder casing).
func _inside(path, mod_dir):
	var prefix = mod_dir + "/"
	if path.find("\\") != -1 or path.length() <= prefix.length():
		return false
	var head = path.substr(0, prefix.length())
	if OS.get_name() == "Windows":
		if head.nocasecmp_to(prefix) != 0:
			return false
	elif head != prefix:
		return false
	for segment in path.split("/"):
		if segment == "..":
			return false
	return true


func _is_number(value):
	return typeof(value) == TYPE_INT or typeof(value) == TYPE_REAL


# --- mod hash (spec §9) -----------------------------------------------------

# Returns {"hash": "sha256:<hex>", "error": ""}, or a non-empty error.
# Per file: File.get_sha256 (verified to exist and match Python in stock
# 3.0.6, hash-speed case, 2026-11-30); the pure-GDScript copy only if the
# engine lacks it (untested: stock 3.0.6 has it). The index text holds NUL
# bytes, which a GDScript String cannot carry, so it is hashed as bytes with
# the pure copy (small: one line per file).
func _mod_hash(mod_dir):
	var files = []
	var error = _list_files(mod_dir, "", 0, files)
	if error != "":
		return {"hash": "", "error": error}
	var hasher = File.new()
	var native = hasher.has_method("get_sha256")
	var rows = []
	for rel in files:
		var digest = ""
		if native:
			digest = hasher.call("get_sha256", mod_dir + "/" + rel)
		else:
			digest = _file_sha256_pure(mod_dir + "/" + rel)
		if typeof(digest) != TYPE_STRING or digest.length() != 64:
			return {"hash": "", "error": "cannot read " + rel}
		rows.append([rel.to_utf8(), digest])
	rows.sort_custom(self, "_row_less")
	var text = PoolByteArray()
	for row in rows:
		text.append_array(row[0])
		text.append(0)
		text.append_array(row[1].to_ascii())
		text.append(10)
	return {"hash": "sha256:" + _hex(_sha256(text)), "error": ""}


# Appends paths relative to root (`/` separators) of every file below
# root/rel. Returns "" or what went wrong. Hidden files count (§9: no
# exclusions). A link is listed as what it points at (see MAX_DEPTH).
# MAX_DEPTH and MAX_FILES are part of the hash contract (§9): the manager
# applies the same caps.
func _list_files(root, rel, depth, out):
	if depth > MAX_DEPTH:
		return "folders nested deeper than %d (a link loop?)" % MAX_DEPTH
	var path = root if rel == "" else root + "/" + rel
	var d = Directory.new()
	if d.open(path) != OK:
		return "cannot list " + path
	d.list_dir_begin(true, false)
	var subdirs = []
	var entry_name = d.get_next()
	while entry_name != "":
		var child = entry_name if rel == "" else rel + "/" + entry_name
		if d.current_is_dir():
			subdirs.append(child)
		else:
			var filename = entry_name.to_lower()
			if filename == "wonderdraft.exe" or filename == "wonderdraft.pck":
				d.list_dir_end()
				return "Wonderdraft installation file in mod folder: " + child
			out.append(child)
			if out.size() > MAX_FILES:
				d.list_dir_end()
				return "more than %d files" % MAX_FILES
		entry_name = d.get_next()
	d.list_dir_end()
	for sub in subdirs:
		var error = _list_files(root, sub, depth + 1, out)
		if error != "":
			return error
	return ""


# Sort by UTF-8 bytes (§9). String order in Godot is by UTF-16 unit on
# Windows, which differs for some characters.
func _row_less(a, b):
	var x = a[0]
	var y = b[0]
	for k in range(min(x.size(), y.size())):
		if x[k] != y[k]:
			return x[k] < y[k]
	return x.size() < y.size()


func _file_sha256_pure(path):
	var f = File.new()
	if f.open(path, File.READ) != OK:
		return ""
	var data = f.get_buffer(f.get_len())
	f.close()
	return _hex(_sha256(data))


# --- fingerprint (spec §5) --------------------------------------------------

# Size and modified time of the executable and the .pck beside it. Each file
# is opened read-only only for get_len() (Godot 3.0 has no size-by-path call);
# no bytes are read. Agrees with Python's os.stat (size,
# int(st_mtime)) for the stock 3.0.6 exe and a missing pck (verified, fixture
# case `fingerprint-match`, 2026-11-30), and equals the CLI's for the macOS
# app's exe and Resources pack (verified live on macOS, 2026-12-11).
func _compute_fingerprint():
	var exe = OS.get_executable_path().replace("\\", "/")
	return {"exe": _stamp(exe), "pck": _stamp(_pack_path(exe))}


# The .pck beside the executable; failing that, for an executable in a macOS
# app's Contents/MacOS, Contents/Resources/<name>.pck. Godot looks in the
# same two places. Same rule as fingerprint::pck_path.
func _pack_path(exe):
	var beside = exe.get_basename() + ".pck"
	if File.new().file_exists(beside):
		return beside
	var folder = exe.get_base_dir()
	if folder.get_file() == "MacOS" and folder.get_base_dir().get_file() == "Contents":
		return folder.get_base_dir() + "/Resources/" + exe.get_file().get_basename() + ".pck"
	return beside


func _stamp(path):
	var stamp = {"name": path.get_file(), "size": -1, "mtime": -1}
	var f = File.new()
	if not f.file_exists(path):
		return stamp
	if f.open(path, File.READ) == OK:
		stamp["size"] = f.get_len()
		f.close()
	stamp["mtime"] = f.get_modified_time(path)
	return stamp


# Names compare without case (Windows file names); sizes and times as whole
# numbers (JSON numbers arrive as floats, exact below 2^53).
func _same_fingerprint(a, b):
	if typeof(a) != TYPE_DICTIONARY:
		return false
	for part in ["exe", "pck"]:
		if not a.has(part) or typeof(a[part]) != TYPE_DICTIONARY:
			return false
		var stamp = a[part]
		if str(_dget(stamp, "name", "")).nocasecmp_to(b[part]["name"]) != 0:
			return false
		for key in ["size", "mtime"]:
			var value = _dget(stamp, key, null)
			if not _is_number(value) or int(value) != b[part][key]:
				return false
	return true


# Prefer the release constant used by Help, then try the fallback settings.
func _find_version_setting():
	if has_node("/root/global"):
		var version = get_node("/root/global").get("VERSION") # gd30-ok: Object.get
		if typeof(version) == TYPE_STRING and version != "":
			return {"key": "global.VERSION", "value": version}
	for key in VERSION_KEYS:
		if ProjectSettings.has_setting(key):
			var value = ProjectSettings.get_setting(key)
			if typeof(value) == TYPE_STRING and value != "":
				return {"key": key, "value": value}
	return null


func _engine_string():
	var info = Engine.get_version_info()
	return "%s.%s.%s-%s" % [_dget(info, "major", "?"), _dget(info, "minor", "?"), _dget(info, "patch", "?"), _dget(info, "status", "?")]


# --- copied from Worldmap MCP (our MIT code; NOTICE.md) ----------------------

# From the bridge's _state_directory; our own variable and folder names, and
# HOME on macOS and Linux. Same rule as StateDir::resolve.
func _state_directory():
	var override = OS.get_environment(STATE_DIR_ENV).replace("\\", "/")
	if override.is_abs_path():
		return override
	if OS.get_name() == "Windows":
		return OS.get_environment("USERPROFILE").replace("\\", "/") + "/" + STATE_DIRECTORY
	return OS.get_environment("HOME") + "/" + STATE_DIRECTORY


# Dictionary.get(key, default) arrived in Godot 3.1; 3.0 needs has().
func _dget(d, key, default_value):
	return d[key] if d.has(key) else default_value


# Adapted from the bridge's _log: line format <unix>\t<kind>\t... (spec §6).
func _append_log(text):
	var line = "%d\t%s" % [OS.get_unix_time(), text]
	print("[cartouche] " + line)
	var path = _state + "/" + LOG_FILE
	var f = File.new()
	var err = f.open(path, File.READ_WRITE) if f.file_exists(path) else f.open(path, File.WRITE)
	if err != OK:
		return
	f.seek_end()
	f.store_line(line)
	f.close()


# _hex, _rotr, _sha256 and the constants: copied unchanged from the bridge.
const MASK32 = 0xFFFFFFFF
const SHA256_K = [
	0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
	0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
	0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
	0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
	0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
	0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
	0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
	0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
]
const SHA256_H0 = [
	0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
]


func _hex(bytes):
	var digits = "0123456789abcdef"
	var out = ""
	for i in range(bytes.size()):
		out += digits.substr(bytes[i] >> 4, 1) + digits.substr(bytes[i] & 15, 1)
	return out


func _rotr(x, n):
	return ((x >> n) | (x << (32 - n))) & MASK32


# FIPS 180-4 over 64-bit GDScript ints, masked to 32 bits.
func _sha256(data):
	var msg = PoolByteArray()
	msg.append_array(data)
	var bit_length = data.size() * 8
	msg.append(0x80)
	while msg.size() % 64 != 56:
		msg.append(0)
	for i in range(7, -1, -1):
		msg.append((bit_length >> (i * 8)) & 0xFF)
	var h = SHA256_H0.duplicate()
	var w = []
	w.resize(64)
	for offset in range(0, msg.size(), 64):
		for t in range(16):
			var o = offset + t * 4
			w[t] = (msg[o] << 24) | (msg[o + 1] << 16) | (msg[o + 2] << 8) | msg[o + 3]
		for t in range(16, 64):
			var s0 = _rotr(w[t - 15], 7) ^ _rotr(w[t - 15], 18) ^ (w[t - 15] >> 3)
			var s1 = _rotr(w[t - 2], 17) ^ _rotr(w[t - 2], 19) ^ (w[t - 2] >> 10)
			w[t] = (w[t - 16] + s0 + w[t - 7] + s1) & MASK32
		var a = h[0]
		var b = h[1]
		var c = h[2]
		var d = h[3]
		var e = h[4]
		var f = h[5]
		var g = h[6]
		var hh = h[7]
		for t in range(64):
			var S1 = _rotr(e, 6) ^ _rotr(e, 11) ^ _rotr(e, 25)
			var ch = (e & f) ^ ((~e) & MASK32 & g)
			var temp1 = (hh + S1 + ch + SHA256_K[t] + w[t]) & MASK32
			var S0 = _rotr(a, 2) ^ _rotr(a, 13) ^ _rotr(a, 22)
			var maj = (a & b) ^ (a & c) ^ (b & c)
			var temp2 = (S0 + maj) & MASK32
			hh = g
			g = f
			f = e
			e = (d + temp1) & MASK32
			d = c
			c = b
			b = a
			a = (temp1 + temp2) & MASK32
		h[0] = (h[0] + a) & MASK32
		h[1] = (h[1] + b) & MASK32
		h[2] = (h[2] + c) & MASK32
		h[3] = (h[3] + d) & MASK32
		h[4] = (h[4] + e) & MASK32
		h[5] = (h[5] + f) & MASK32
		h[6] = (h[6] + g) & MASK32
		h[7] = (h[7] + hh) & MASK32
	var out = PoolByteArray()
	for word in h:
		out.append((word >> 24) & 0xFF)
		out.append((word >> 16) & 0xFF)
		out.append((word >> 8) & 0xFF)
		out.append(word & 0xFF)
	return out


# The mod dock: a column of one toggle button per mod panel, and the open
# panel beside it (a title, a close button, the mod's controls scrolling).
# One panel open at a time. No colours or fonts of its own: the theme wins.
class CartoucheDock extends HBoxContainer:
	var panel_width = 260
	var _column = null  # PanelContainer around the buttons
	var _buttons = null  # VBoxContainer of toggle Buttons
	var _panel = null  # PanelContainer: title row and scroller
	var _title = null
	var _close = null  # Button with the skin's close icon
	var _holder = null  # VBoxContainer holding each tool's content
	var _tools = {}  # key -> {"button", "content", "title"}
	var _order = []  # keys in the order added
	var _open = ""

	func _init():
		mouse_filter = MOUSE_FILTER_IGNORE
		add_constant_override("separation", 0)
		_column = PanelContainer.new()
		_column.size_flags_vertical = SIZE_EXPAND_FILL
		add_child(_column)
		_buttons = VBoxContainer.new()
		_column.add_child(_buttons)
		_panel = PanelContainer.new()
		_panel.size_flags_vertical = SIZE_EXPAND_FILL
		add_child(_panel)
		var inside = VBoxContainer.new()
		_panel.add_child(inside)
		var row = HBoxContainer.new()
		inside.add_child(row)
		_title = Label.new()
		_title.size_flags_horizontal = SIZE_EXPAND_FILL
		_title.clip_text = true
		row.add_child(_title)
		# The skin's own close icon (fit sets it): its font may lack a ✕.
		_close = Button.new()
		_close.flat = true
		_close.hint_tooltip = "Close"
		_close.connect("pressed", self, "close")
		row.add_child(_close)
		var scroll = ScrollContainer.new()
		scroll.size_flags_vertical = SIZE_EXPAND_FILL
		scroll.scroll_horizontal_enabled = false
		inside.add_child(scroll)
		_holder = VBoxContainer.new()
		_holder.size_flags_horizontal = SIZE_EXPAND_FILL
		scroll.add_child(_holder)
		_refresh()

	# Adds a tool (or returns the one already under key); returns the
	# VBoxContainer its controls go in.
	func add_tool(key, title, icon):
		if _tools.has(key):
			return _tools[key]["content"]
		var button = Button.new()
		button.toggle_mode = true
		button.hint_tooltip = title
		# Godot 3.0: `is` on a non-object is an error, so test the type first.
		if typeof(icon) == TYPE_OBJECT and icon is Texture:
			button.icon = icon
		else:
			button.text = title.substr(0, 1).to_upper()
		button.connect("pressed", self, "toggle", [key])
		_buttons.add_child(button)
		var content = VBoxContainer.new()
		content.size_flags_horizontal = SIZE_EXPAND_FILL
		content.hide()
		_holder.add_child(content)
		_tools[key] = {"button": button, "content": content, "title": title}
		_order.append(key)
		_refresh()
		return content

	func has_tool(key):
		return _tools.has(key)

	# Hides (and closes) a tool whose mod is not running.
	func set_shown(key, shown):
		if not _tools.has(key) or _tools[key]["button"].visible == shown:
			return
		_tools[key]["button"].visible = shown
		if not shown and _open == key:
			_open = ""
		_refresh()

	func _any_shown():
		for key in _order:
			if _tools[key]["button"].visible:
				return true
		return false

	func open(key):
		if not _tools.has(key) or not _tools[key]["button"].visible:
			return
		_open = key
		_refresh()

	func close():
		_open = ""
		_refresh()

	func toggle(key):
		if _open == key:
			close()
		else:
			open(key)

	func open_key():
		return _open

	# Lays the dock over rect's left edge, as tall as rect, in theme.
	func fit(rect, theme_now):
		if theme != theme_now:
			theme = theme_now
		var close_icon = get_icon("close", "WindowDialog")
		if _close.icon != close_icon:
			_close.icon = close_icon
		rect_global_position = rect.position
		_panel.rect_min_size = Vector2(panel_width, 0)
		rect_size = Vector2(0, rect.size.y)
		visible = _any_shown()

	func _refresh():
		for key in _order:
			var tool_entry = _tools[key]
			tool_entry["content"].visible = key == _open
			tool_entry["button"].pressed = key == _open
		_column.visible = _any_shown()
		_panel.visible = _open != ""
		if _open != "":
			_title.text = _tools[_open]["title"]
		rect_size = Vector2(0, rect_size.y)


# A mod's panel, returned by CreateModTool. Each Create* adds one control to
# the panel and returns it; names and argument order follow Dungeondraft's
# panel helpers. Controls made with an id remember their value (Task 4).
# Bad arguments: one loader.log line and null, never an error in the mod.
class CartouchePanel extends Reference:
	var title = ""
	var icon = null
	var mod_index = 0
	var panel_id = ""
	var _loader = null
	var _info = {}
	var _content = null

	func _init(loader, info, content, panel_title, panel_icon):
		_loader = loader
		_info = info
		_content = content
		title = panel_title
		icon = panel_icon
		mod_index = info["index"]

	func CreateLabel(text):
		var label = Label.new()
		label.text = str(text)
		return _add(label)

	# A longer text that wraps to the panel's width.
	func CreateNote(text):
		var label = Label.new()
		label.text = str(text)
		label.autowrap = true
		return _add(label)

	func CreateSeparator():
		return _add(HSeparator.new())

	# icon: as CreateModTool's (a Texture, a path in the mod's folder, null).
	# A bad icon is logged and the button made without one.
	func CreateButton(text, button_icon):
		var button = Button.new()
		button.text = str(text)
		var texture = _loader._panel_icon(_info, button_icon)
		if typeof(texture) == TYPE_STRING:
			_refused(texture)
		elif texture != null:
			button.icon = texture
		return _add(button)

	func CreateCheckButton(text, id, value):
		if not _good_id(id):
			return null
		var check = CheckButton.new()
		check.text = str(text)
		check.pressed = _remember(id, check, bool(value))
		_watch(id, check, "toggled")
		return _add(check)

	func CreateSlider(id, value, min_value, max_value, step, allow_lesser):
		if not _good_id(id):
			return null
		if not (_number(value) and _number(min_value) and _number(max_value) and _number(step)):
			return _refused("slider %s needs numbers for value, min, max and step" % id)
		var slider = HSlider.new()
		slider.min_value = min_value
		slider.max_value = max_value
		slider.step = step
		# Range.allow_lesser is from Godot 3.1; set() leaves it out on 3.0.
		slider.set("allow_lesser", bool(allow_lesser))
		slider.value = _remember(id, slider, float(value))
		_watch(id, slider, "value_changed")
		return _add(slider)

	# options: an Array of texts; selected: an index (or one of the texts).
	# Returns the OptionButton; its label sits to its left.
	func CreateLabeledDropdownMenu(id, label, options, selected):
		if not _good_id(id):
			return null
		if typeof(options) != TYPE_ARRAY and typeof(options) != TYPE_STRING_ARRAY:
			return _refused("dropdown %s needs an Array of options" % id)
		var row = HBoxContainer.new()
		row.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		var text = Label.new()
		text.text = str(label)
		row.add_child(text)
		var dropdown = OptionButton.new()
		dropdown.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		dropdown.clip_text = true
		for option in options:
			dropdown.add_item(str(option))
		var index = selected
		if typeof(selected) == TYPE_STRING:
			index = Array(options).find(selected)
		if typeof(index) != TYPE_INT and typeof(index) != TYPE_REAL:
			index = 0
		index = int(_remember(id, dropdown, int(index)))
		if index >= 0 and index < dropdown.get_item_count():
			dropdown.select(index)
		_watch(id, dropdown, "item_selected")
		_add(row)
		row.add_child(dropdown)
		return dropdown

	func CreateLineEdit(id, text, placeholder):
		if not _good_id(id):
			return null
		var line = LineEdit.new()
		line.placeholder_text = str(placeholder)
		line.text = _remember(id, line, str(text))
		_watch(id, line, "text_changed")
		return _add(line)

	# Any Control of the mod's own that is not yet in the tree.
	func AddControl(control):
		if typeof(control) != TYPE_OBJECT or not (control is Control):
			return _refused("AddControl takes a Control")
		if control.get_parent() != null:
			return _refused("AddControl takes a Control that has no parent yet")
		return _add(control)

	# The remembered value of a control made with this id, or null.
	func Get(id):
		var mine = _values()
		if typeof(id) == TYPE_STRING and mine.has(id):
			return mine[id]
		return null

	# The value a control starts from: the remembered one when it is of the
	# control's kind (a number for a slider or dropdown, true/false for a
	# check button, text for a line edit), else default.
	func _remember(id, control, default):
		var mine = _values()
		if not mine.has(id):
			return default
		var value = mine[id]
		var number = typeof(value) == TYPE_INT or typeof(value) == TYPE_REAL
		if control is CheckButton and typeof(value) == TYPE_BOOL:
			return value
		if (control is Range or control is OptionButton) and number:
			return value
		if control is LineEdit and typeof(value) == TYPE_STRING:
			return value
		return default

	# Saves the control's value whenever the user changes it. Connected
	# after the start value is set, so setting it saves nothing.
	func _watch(id, control, signal_name):
		control.connect(signal_name, self, "_on_changed", [id])

	func _on_changed(value, id):
		_values()[id] = value
		_loader._save_panel_values(_info)

	# This panel's part of the mod's values (made on first use).
	func _values():
		var all = _loader._panel_values_of(_info)
		if not all.has(panel_id) or typeof(all[panel_id]) != TYPE_DICTIONARY:
			all[panel_id] = {}
		return all[panel_id]

	func _add(control):
		if control.size_flags_horizontal == 0 or control is Range or control is LineEdit:
			control.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		_content.add_child(control)
		return control

	func _good_id(id):
		if typeof(id) == TYPE_STRING and id.length() > 0 and id.length() <= 64:
			return true
		_refused("a control id must be a non-empty text, got %s" % str(id))
		return false

	func _number(value):
		return typeof(value) == TYPE_INT or typeof(value) == TYPE_REAL

	func _refused(why):
		return _loader._panel_refused(_info["id"], why)

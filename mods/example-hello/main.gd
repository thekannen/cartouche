extends Node

# Example mod: appends one line to hello.log in its own data folder each time
# Wonderdraft starts. It touches nothing in Wonderdraft. It writes to the data
# folder, not the mod folder: the loader hashes the mod folder, and a changed
# hash would skip the mod at the next start.
#
# It also makes a small panel in Cartouche's mod dock (open it from the Mods
# menu): a note and a check button that turns the line on or off. Cartouche
# remembers the check button's value in the data folder.

var _info = {}
var _greet = null  # the panel's CheckButton


func _cartouche_init(info):
	_info = info
	var panel = Cartouche.CreateModTool(self, "hello", "Example: hello", null)
	if panel == null:
		return  # Cartouche logged why; the mod still runs.
	panel.CreateNote("Writes one line to hello.log in this mod's data folder each time Wonderdraft starts.")
	_greet = panel.CreateCheckButton("Write the line", "greet", true)


func _ready():
	if _greet != null and not _greet.pressed:
		return
	var path = str(_info["data_dir"]) + "/hello.log"
	var f = File.new()
	var mode = File.READ_WRITE if f.file_exists(path) else File.WRITE
	if f.open(path, mode) != OK:
		return
	f.seek_end()
	f.store_line("example-hello started on Wonderdraft " + str(_info["wonderdraft_version"]))
	f.close()

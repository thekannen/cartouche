extends Node

# Fixture mod: starts cleanly and leaves <data_dir>/ran.txt as proof (its
# own writable folder; the mod folder is hashed, so it writes nothing there).

var _data_dir = ""


func _cartouche_init(info):
	_data_dir = info["data_dir"]


func _ready():
	var f = File.new()
	if f.open(_data_dir + "/ran.txt", File.WRITE) == OK:
		f.store_line("ran")
		f.close()

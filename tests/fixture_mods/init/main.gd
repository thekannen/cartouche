extends Node

# Fixture mod: keeps the info the loader passes to _cartouche_init, then in
# _ready writes it with its own node path to <data_dir>/info.json.

var _info = {}


func _cartouche_init(info):
	_info = info


func _ready():
	var f = File.new()
	if f.open(_info["data_dir"] + "/info.json", File.WRITE) == OK:
		f.store_string(to_json({"info": _info, "path": str(get_path())}))
		f.close()

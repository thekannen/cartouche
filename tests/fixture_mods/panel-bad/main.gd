extends Node

# Fixture mod: bad CreateModTool arguments each give null and a log line, and
# the mod keeps running; then one good call. Writes <data_dir>/bad.json.

func _cartouche_init(info):
	var stranger = Node.new()
	var calls = [
		Cartouche.CreateModTool(null, "settings", "Bad", null),
		Cartouche.CreateModTool(stranger, "settings", "Bad", null),
		Cartouche.CreateModTool(self, "a/b", "Bad", null),
		Cartouche.CreateModTool(self, "settings", "Bad", "../x.png"),
		Cartouche.CreateModTool(self, "settings", "Bad", "res://icon.png"),
		Cartouche.CreateModTool(self, "settings", "Bad", "missing.png"),
	]
	stranger.free()
	var nulls = []
	for result in calls:
		nulls.append(result == null)
	var good = Cartouche.CreateModTool(self, "settings", "Panel Bad", null)
	var f = File.new()
	if f.open(info["data_dir"] + "/bad.json", File.WRITE) == OK:
		f.store_string(to_json({"nulls": nulls, "good": good != null}))
		f.close()

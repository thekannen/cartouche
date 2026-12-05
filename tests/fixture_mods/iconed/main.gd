extends Node

# Fixture mod: a panel with no icon argument, so it takes mod.json's icon
# (64x32, scaled to 20x10). Writes <data_dir>/icon.json with its size.

func _cartouche_init(info):
	var panel = Cartouche.CreateModTool(self, "p", "Iconed", null)
	var size = null
	if panel != null and panel.icon != null:
		size = [panel.icon.get_width(), panel.icon.get_height()]
	var f = File.new()
	if f.open(info["data_dir"] + "/icon.json", File.WRITE) == OK:
		f.store_string(to_json({"panel_icon": size}))
		f.close()

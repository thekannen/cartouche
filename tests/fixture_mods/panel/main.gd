extends Node

# Fixture mod: makes a panel through the autoload `Cartouche`, calls every
# helper once and writes <data_dir>/panel.json with what came back.

func _cartouche_init(info):
	var panel = Cartouche.CreateModTool(self, "settings", "Panel Mod", "icons/panel.png")
	var made = []
	made.append(panel.CreateLabel("Options"))
	made.append(panel.CreateNote("A longer note, which wraps in the panel."))
	made.append(panel.CreateSeparator())
	made.append(panel.CreateButton("Do it", null))
	made.append(panel.CreateCheckButton("Enabled", "enabled", true))
	made.append(panel.CreateSlider("size", 10.0, 0.0, 100.0, 1.0, false))
	made.append(panel.CreateLabeledDropdownMenu("mode", "Mode", ["one", "two", "three"], 1))
	made.append(panel.CreateLineEdit("title", "hello", "Title"))
	made.append(panel.AddControl(Control.new()))
	var names = []
	for control in made:
		names.append("null" if control == null else control.get_class())
	var again = Cartouche.CreateModTool(self, "settings", "Panel Mod", "icons/panel.png")
	var report = {
		"controls": names,
		"same_panel": again == panel,
		"info_is_cartouche": info["cartouche"] == Cartouche,
		# What the controls start from (remembered values, else the defaults).
		"start": {
			"enabled": made[4].pressed,
			"size": made[5].value,
			"mode": made[6].selected,
			"title": made[7].text,
			"get_size": panel.Get("size"),
		},
	}
	var f = File.new()
	if f.open(info["data_dir"] + "/panel.json", File.WRITE) == OK:
		f.store_string(to_json(report))
		f.close()

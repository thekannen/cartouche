extends Node

# Fixture mod: a second mod with a panel of the same id ("settings"), made
# through info["cartouche"] rather than the autoload's name.

func _cartouche_init(info):
	var panel = info["cartouche"].CreateModTool(self, "settings", "Panel Other", null)
	panel.CreateLabel("Other")

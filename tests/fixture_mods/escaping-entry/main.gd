extends Node

# Fixture mod: never started. Its plan entry points at ../good/main.gd, which
# the loader must refuse as outside this mod's folder.

func _ready():
	print("escaping-entry: should never be called")

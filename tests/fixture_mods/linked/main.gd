extends Node

# Fixture mod: the runner adds a junction inside this folder after the plan
# is written, so the loader must not start it.

func _ready():
	print("linked: should never be called")

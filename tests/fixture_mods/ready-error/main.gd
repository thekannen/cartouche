extends Node

# Fixture mod: a runtime error inside _ready (a method call on null).

func _ready():
	var nothing = null
	nothing.this_method_does_not_exist()
	print("ready-error: after the error")

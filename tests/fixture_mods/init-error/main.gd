extends Node

# Fixture mod: a runtime error inside _cartouche_init (a method call on null).

func _cartouche_init(info):
	var nothing = null
	nothing.this_method_does_not_exist()
	print("init-error: after the error")

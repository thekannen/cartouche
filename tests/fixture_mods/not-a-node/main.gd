extends Reference

# Fixture mod: its entry script is not a Node, so the loader must skip it.

func _cartouche_init(info):
	print("not-a-node: should never be called")

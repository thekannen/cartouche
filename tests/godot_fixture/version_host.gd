extends Node

const VERSION = "9.9.9-fixture"

# For the restart-guard case: the loader's checks, as on Wonderdraft's
# `global` (null is_modified: no map open).
var is_modified = null


func handle_quit():
	pass


func is_busy():
	return false

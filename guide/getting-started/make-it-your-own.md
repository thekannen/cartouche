# Make it your own

Turn the practice mod into a new mod with your own name and idea, and use the code in the tutorials.

Do this between steps 3 and 4, once `hello-map` works.

## 1. Give it its own name

Every mod on the community list needs an id no other mod has. The page below
builds a small mod called `map-facts`; use your own name for yours.

1. Close the folder in Visual Studio Code. Copy your `hello-map` folder, and
   rename the copy to your new id, such as `map-facts`. Keep the old one to look
   things up in.
2. Open the new folder in Visual Studio Code. In `mod.json`, change `id` to the
   same id, and `name` to the name people should see, such as `Map facts`.
3. In `main.gd`, change `"Hello map"` to that name too.
4. On Cartouche's **Developer** page, press **Use Local Project…** and choose
   the new folder. Press **Run in Wonderdraft**: the **Mods** menu should show
   the new name.

Choose the id with care. Once people have installed your mod, a new id makes it
a different mod to Cartouche.

## 2. Find what your idea needs

| Your mod should | Read |
| --- | --- |
| know what map is open, or what is on it | [Reading the map](../tutorials/reading-the-map.md) |
| add symbols | [Placing symbols with undo](../tutorials/placing-symbols-with-undo.md) |
| add text, roads or borders | [Labels, paths and regions](../tutorials/labels-paths-regions.md) |
| do something when a map is opened or saved | [Reacting to map open and save](../tutorials/reacting-to-map-open-and-save.md) |
| save the map as an image | [Exporting an image](../tutorials/exporting-an-image.md) |
| remember more than its panel's settings | [Saving mod data](../tutorials/saving-mod-data.md) |
| do something else | [Wonderdraft's classes](../reference/wonderdraft/README.md), to see what there is to work with |

Start with the smallest part of your idea that does something you can see.
Check the [rules for mods](rules.md) early too, so you don't build something
that can't be shared.

## 3. Put a tutorial's code to work

Most tutorials give you a function. A function does nothing until something
**calls** it, which means writing its name followed by brackets, as in
`describe_map()`. A button is an easy way to do that.

This is a whole `main.gd` that puts `describe_map`, from
[Reading the map](../tutorials/reading-the-map.md), behind a button:

```gdscript
extends Node

var _panel = null
var _answer = null


func _cartouche_init(info):
	_panel = Cartouche.CreateModTool(self, "main", "Map facts", null)
	if _panel == null:
		return
	var button = _panel.CreateButton("Describe the map", null)
	button.connect("pressed", self, "_on_describe")
	_answer = _panel.CreateNote("")


func _on_describe():
	_answer.text = describe_map()


# From here on, copied from the tutorial.

func _global():
	return get_node("/root/global") if has_node("/root/global") else null


func describe_map():
	var g = _global()
	if g == null or g.canvas == null:
		return "no map open"
	return "%s, %d x %d, %s" % [
		g.map_file_path if g.map_file_path != null else "unsaved map",
		g.map_width, g.map_height,
		"changed" if g.is_modified else "saved"]
```

To use any other tutorial's function, do the same three things:

1. Copy the function to the end of `main.gd`. Copy any other function it uses
   too, such as `_global` here. A file can hold each name only once.
2. Add a button in `_cartouche_init`, and connect it to a function of your own.
3. In that function, call the tutorial's one. If its first line has names in
   the brackets, give it a value for each, in the same order.

Two words the tutorials use:

- A **node** is one part of the running program: a button, a symbol on the map,
  your mod. Nodes sit inside other nodes, like folders in folders.
- A **path** such as `/root/global` says where a node is.
  `get_node("/root/global")` gets that node, so your code can use it.

A mod that changes the map can spoil it. Until you trust yours, press **Choose
Test Map…** on the **Developer** page, so each run opens a copy.

## Next

**Step 4: [Sharing your mod](sharing.md).** Put it on GitHub, so other people
can install it.

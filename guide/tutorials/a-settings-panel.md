# A settings panel

Give your mod a panel in Cartouche's mod dock, with controls that remember the user's choices.

## The panel

```gdscript
extends Node

var _panel = null


func _cartouche_init(info):
	_panel = Cartouche.CreateModTool(self, "settings", "Coastline helper", "icons/panel.png")
	if _panel == null:
		return
	_panel.CreateLabel("Coastline helper")
	_panel.CreateNote("Roughens the coast of the open map.")
	_panel.CreateSeparator()
```

`CreateModTool` adds a button to the dock (a strip over the left edge of
the map) and an item to the **Mods** menu. Either one opens and closes the
panel. Make the panel in `_cartouche_init`, so it is there as soon as
Wonderdraft is.

The icon is the path of a PNG inside your mod's folder, or `null` for a
button that shows the panel name's first letter.

> **Note:** On any bad argument, `CreateModTool` and every helper return
> `null` and write one `panel` line to `loader.log`. Check for `null`
> before using the panel.

## Controls that remember

```gdscript
	var strength = _panel.CreateSlider("strength", 0.5, 0.0, 1.0, 0.05, false)
	strength.connect("value_changed", self, "_on_strength")
	_panel.CreateCheckButton("Keep islands", "islands", true)
	_panel.CreateLabeledDropdownMenu("style", "Style", ["Gentle", "Jagged"], 0)
	_panel.CreateLineEdit("prefix", "", "Label prefix")
```

The first text argument of each of these is the control's **id**. A
control with an id saves its value whenever the user changes it, and
starts from that saved value next time. The value you pass is only the
default.

Each helper returns the Godot control it made: an `HSlider`, a
`CheckButton`, an `OptionButton` or a `LineEdit`. Connect their normal
signals.

## Reading values

```gdscript
func _on_strength(value):
	print("strength is now ", value)


func _run():
	var keep_islands = _panel.Get("islands")
	if keep_islands == null:
		keep_islands = true
	print("style index: ", _panel.Get("style"))
```

`Get(id)` returns the saved value, or `null` if the user hasn't changed
that control yet. So fall back to your default.

## A button that does something

```gdscript
	var run = _panel.CreateButton("Roughen now", null)
	run.connect("pressed", self, "_run")
```

## Your own controls

```gdscript
	var picker = ColorPickerButton.new()
	picker.color = Color(0.2, 0.4, 0.8)
	_panel.AddControl(picker)
```

`AddControl` takes any `Control` that isn't in the tree yet. Its value is
not saved for you; see [Saving mod data](saving-mod-data.md).

> **Note:** Cartouche sets no colours or fonts. Panels use Wonderdraft's
> own look, and they stay open while Wonderdraft opens maps.

Reference: [Cartouche.CreateModTool](../reference/cartouche/cartouche.md),
[ModTool](../reference/cartouche/mod-tool.md).

Verified in stock Godot 3.0.6 by Cartouche's fixture cases `mod-panel`,
`mod-panel-bad-args`, `panel-values`, `panel-values-corrupt` and
`dock-reload`. How the dock looks inside Wonderdraft is untested.

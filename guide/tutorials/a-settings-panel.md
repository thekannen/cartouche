# A settings panel

Give your mod a panel in Cartouche's mod dock, with controls that remember the user's choices.

This is step 2 of 5, after [Your first mod](../getting-started/your-first-mod.md).
It turns `hello-map` into a mod you can see and use.

## The whole script

Open `main.gd` in your `hello-map` folder, delete everything in it, and copy
this in:

```gdscript
extends Node

var _panel = null
var _greeting = null


func _cartouche_init(info):
	_panel = Cartouche.CreateModTool(self, "main", "Hello map", null)
	if _panel == null:
		return
	_panel.CreateNote("Type a name and press the button.")
	_panel.CreateLineEdit("who", "", "Your name")
	_panel.CreateCheckButton("Say it loudly", "loud", false)
	var button = _panel.CreateButton("Say hello", null)
	button.connect("pressed", self, "_on_say_hello")
	_greeting = _panel.CreateLabel("")


func _on_say_hello():
	var who = _panel.Get("who")
	if who == null or who == "":
		who = "map"
	var text = "Hello, " + who + "!"
	if _panel.Get("loud"):
		text = text.to_upper()
	_greeting.text = text
```

## Try it

1. Save the file. Close Wonderdraft if it's open, and press **Run in
   Wonderdraft** on Cartouche's **Developer** page.
2. Make a new map, or open one you don't mind changing. The dock is hidden on
   the start screen.
3. Choose **Mods ▸ Hello map**, or press the button with an **H** on the left
   edge of the map. Your panel opens.
4. Type a name, press **Say hello**, and the greeting appears below it.

Cartouche remembers what people set in your panel. You won't see that here:
each run from the **Developer** page starts afresh. You will once the mod is
installed, in step 4.

No panel? [Testing your mod](../getting-started/testing.md) shows how to find
out why.

## How it works

**The panel.** `CreateModTool` adds a button to the dock (a strip over the left
edge of the map) and an item to the **Mods** menu. Either one opens and closes
the panel. Make the panel in `_cartouche_init`, so it is there as soon as
Wonderdraft is.

Its last value is the button's icon: `null`, or the path of a PNG inside your
mod's folder, such as `"icons/panel.png"`. With `null` the button shows the
icon your `mod.json` names, or else the panel name's first letter.

> **Note:** If anything you pass is wrong, such as an icon file that isn't
> there, `CreateModTool` makes no panel. It returns `null` and writes one
> `panel` line to `loader.log`. That's why the script checks for `null`.

**The controls.** Each `Create…` line adds one control below the last. `"who"`
and `"loud"` are **ids**, names you make up for the code to use. A control with
an id saves its value whenever the user changes it, and starts from that saved
value next time. The value you pass is only the default.

**The button.** `connect` says which function to run when something happens:
here, `_on_say_hello` when the button is `pressed`.

**Reading values.** `Get(id)` returns the saved value, or `null` if the user
hasn't changed that control yet. So fall back to your default, as the script
does with `"map"`.

## More controls

These lines go in `_cartouche_init`, with the others:

```gdscript
	var strength = _panel.CreateSlider("strength", 0.5, 0.0, 1.0, 0.05, false)
	strength.connect("value_changed", self, "_on_strength")
	_panel.CreateLabeledDropdownMenu("style", "Style", ["Gentle", "Jagged"], 0)
	_panel.CreateSeparator()
```

A slider also needs its function, at the end of the file:

```gdscript
func _on_strength(value):
	print("strength is now ", value)
```

Each helper returns the Godot control it made: an `HSlider`, a `CheckButton`,
an `OptionButton` or a `LineEdit`. Connect their normal signals.

## Your own controls

These lines go in `_cartouche_init` too:

```gdscript
	var picker = ColorPickerButton.new()
	picker.color = Color(0.2, 0.4, 0.8)
	_panel.AddControl(picker)
```

`AddControl` takes any `Control` that isn't in the tree yet. Its value is
not saved for you; see [Saving mod data](saving-mod-data.md).

> **Note:** Cartouche sets no colours or fonts. Panels use Wonderdraft's
> own look, and they stay open while Wonderdraft opens maps.

## Next

**Step 3: [Testing your mod](../getting-started/testing.md).** See what your
mod prints, and find out why something doesn't work.

Reference: [Cartouche.CreateModTool](../reference/cartouche/cartouche.md),
[ModTool](../reference/cartouche/mod-tool.md). What has been checked, and
where, is at the end of [Saved values](../reference/cartouche/mod-tool.md#saved-values).

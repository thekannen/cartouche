# ModTool

The panel object `Cartouche.CreateModTool` returns. Its helpers fill your panel with controls.

Class: `CartouchePanel` · Extends: [Reference](https://docs.godotengine.org/en/3.0/classes/class_reference.html)

## Description

A panel in Cartouche's mod dock, shaped like Dungeondraft's mod tool panels.
Each `Create*` helper adds one control to the bottom of the panel and
returns it, so you can connect its signals or change it further.

A control made with an `id` remembers its value. When the user changes it,
Cartouche saves the new value to `cartouche-panel.json` in your mod's data
folder. At the next start the control begins from the saved value, and the
value you pass becomes only the default. Read a value from the control
itself, from its signals, or with [Get](#get).

Cartouche sets no colours or fonts, so panels take Wonderdraft's skin.
Panels sit outside Wonderdraft's editor scene and stay, controls and all,
when Wonderdraft reloads the editor.

A bad argument writes one `panel` line to `loader.log` and returns `null`.
It never stops your mod.

## Properties

| Type | Name | Description |
| --- | --- | --- |
| String | `title` | The panel's title, as shown in the dock and the Mods menu. |
| [Texture](https://docs.godotengine.org/en/3.0/classes/class_texture.html) | `icon` | The dock button's icon: the one passed to `CreateModTool`, else your `mod.json` icon, else `null`. |
| String | `panel_id` | The `id` the panel was created with. |
| int | `mod_index` | The mod's position in this start's plan. |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| [Label](https://docs.godotengine.org/en/3.0/classes/class_label.html) | `CreateLabel(text)` | A one-line label. |
| [Label](https://docs.godotengine.org/en/3.0/classes/class_label.html) | `CreateNote(text)` | A label that wraps to the panel's width, for longer text. |
| [HSeparator](https://docs.godotengine.org/en/3.0/classes/class_hseparator.html) | `CreateSeparator()` | A horizontal line between groups of controls. |
| [Button](https://docs.godotengine.org/en/3.0/classes/class_button.html) | `CreateButton(text, icon)` | A push button. `icon` works as in `CreateModTool`, or is `null`. |
| [CheckButton](https://docs.godotengine.org/en/3.0/classes/class_checkbutton.html) | `CreateCheckButton(text, id, value)` | An on/off switch that remembers its value. |
| [HSlider](https://docs.godotengine.org/en/3.0/classes/class_hslider.html) | `CreateSlider(id, value, min, max, step, allow_lesser)` | A slider that remembers its value. |
| [OptionButton](https://docs.godotengine.org/en/3.0/classes/class_optionbutton.html) | `CreateLabeledDropdownMenu(id, label, options, selected)` | A dropdown with a label to its left, which remembers the chosen index. |
| [LineEdit](https://docs.godotengine.org/en/3.0/classes/class_lineedit.html) | `CreateLineEdit(id, text, placeholder)` | A one-line text box that remembers its text. |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `AddControl(control)` | Adds a control of your own. |
| Variant | `Get(id)` | The remembered value of the control made with `id`, or `null`. |

## Method Descriptions

### CreateLabel

`Label CreateLabel(String text)`

Adds a one-line label.

### CreateNote

`Label CreateNote(String text)`

Adds a label that wraps to the panel's width. Use it for a sentence or two
of help.

### CreateSeparator

`HSeparator CreateSeparator()`

Adds a horizontal rule.

### CreateButton

`Button CreateButton(String text, Variant icon)`

Adds a push button. Connect its `pressed` signal. `icon` is a `Texture`, the
path of a PNG inside your mod's folder, or `null`. If the icon is bad, the
problem is logged and the button is made without one.

### CreateCheckButton

`CheckButton CreateCheckButton(String text, String id, bool value)`

Adds an on/off switch. `value` is the default; a remembered value wins.
Connect `toggled(pressed)` to react to it.

### CreateSlider

`HSlider CreateSlider(String id, float value, float min, float max, float step, bool allow_lesser)`

Adds a slider from `min` to `max` in steps of `step`. `value` is the
default; a remembered value wins. `value`, `min`, `max` and `step` must be
numbers. `allow_lesser` only takes effect on Godot 3.1 and later, so on
Wonderdraft's Godot 3.0 it does nothing. Connect `value_changed(value)`.

### CreateLabeledDropdownMenu

`OptionButton CreateLabeledDropdownMenu(String id, String label, Array options, Variant selected)`

Adds a row with a label and a dropdown. `options` is an Array of texts.
`selected` is the default index, or one of the texts. A remembered index
wins. Returns the `OptionButton`; connect `item_selected(index)`.

### CreateLineEdit

`LineEdit CreateLineEdit(String id, String text, String placeholder)`

Adds a one-line text box. `text` is the default; remembered text wins.
`placeholder` shows while the box is empty. Connect `text_changed(text)`.

### AddControl

`Control AddControl(Control control)`

Adds any `Control` of your own that has no parent yet, and returns it. Its
value is not remembered; save what you need in your data folder.

### Get

`Variant Get(String id)`

Returns the remembered value of the control made with `id` on this panel:
a `bool` for a check button, a number for a slider or dropdown, text for a
line edit. Returns `null` if the user has never changed it.

## Control ids

An `id` is 1 to 64 characters of any text. It must be unique within the
panel. Two panels of the same mod each keep their own values.

## Saved values

`cartouche-panel.json` in the mod's data folder holds
`{"format": 1, "values": {"<panel id>": {"<control id>": value}}}`.
Cartouche writes it whenever a remembered control changes. If the file
can't be read, the controls start from their defaults and the bad file is
moved aside to `cartouche-panel.json.bad`. A remembered value of the wrong
kind for its control is ignored.

Verified in stock Godot 3.0.6 by the loader's fixture cases (`mod-panel`,
`panel-values`, `panel-values-corrupt`, `panel-values-tmp-only`,
`dock-reload`).

Verified in Wonderdraft 1.1.8.2:

- On Windows, 2026-12-04 and 2026-12-05, with a panel of a note and a check
  button: the dock's button, tooltip and icon; the panel in Wonderdraft's
  look; the dock hidden on the start screen; the panel staying open when
  another map opens, and following the window's size and the skin;
  Wonderdraft's menus drawn over it; painting on the map beside it; the check
  button's value kept after a restart.
- On macOS, 2026-12-22, with the panels of two released mods: check buttons
  that fit and can be read, dragging a slider, its value kept after a restart,
  and opening and closing the panel from the dock and the **Mods** menu.

Untested there: how the dropdown and the text box look, and the dock on Linux.

## Example

```gdscript
extends Node

var _panel = null
var _spacing = null


func _cartouche_init(info):
	_panel = Cartouche.CreateModTool(self, "settings", "Grid helper", null)
	if _panel == null:
		return
	_panel.CreateNote("Draws a helper grid over the map.")
	var on = _panel.CreateCheckButton("Show grid", "show", true)
	on.connect("toggled", self, "_on_show")
	_spacing = _panel.CreateSlider("spacing", 70.0, 10.0, 300.0, 1.0, false)
	_panel.CreateLabeledDropdownMenu("style", "Style", ["Lines", "Dots"], 0)


func _on_show(pressed):
	print("grid shown: ", pressed, ", spacing ", _spacing.value)
```

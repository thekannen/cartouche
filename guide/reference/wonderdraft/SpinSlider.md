# SpinSlider

A slider paired with a number box that stay in sync.

Extends: [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) · Script: `scripts/ui/spin_slider.gd`

## Description

A slider paired with a number box that stay in sync. Panels use it for numeric settings, and a mod listens for value_changed or sets the value.

## Signals

| Signal | Description |
| --- | --- |
| `value_changed(value)` | Emitted with the new value when the slider or number box changes. *untested* |
| `spinbox_value_changed(value)` | Emitted with the new value when the number box changes. *untested* |
| `edit_completed(value)` | Emitted with the value when the user releases the slider. *untested* |

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `slider` (onready) | `$Slider` | The slider control. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `spinbox` (onready) | `$SpinBox` | The number box control. *untested* |
| bool | `semaphore` | `false` | Guards against the slider and number box updating each other in a loop. *untested* |
| bool | `updating_min_max` | `false` | True while the range is being changed, so no change is emitted. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `init(min_value, max_value, value, step)` | Sets the range, step and starting value on both controls. *untested* |
| void | `update_min_max(min_value, max_value)` | Changes the range without emitting a change. *untested* |
| void | `set_disabled(value)` | Disables or enables both controls. *untested* |
| void | `set_value(value)` | Sets the value on both controls. *untested* |
| float | `get_value()` | Returns the current value. *untested* |
| void | `set_rounded(value)` | Turns rounding to whole numbers on or off for both controls. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*

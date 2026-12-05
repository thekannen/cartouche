# PanTool

The pan tool, the editor's default tool.

Extends: [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) · Script: `scripts/tools/pan_tool.gd`

## Description

The pan tool, the editor's default tool. It only tracks whether the user is dragging the view. Mods can select it to stop another tool from reacting to the mouse.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| bool | `panning` | `false` | True while the left button is held to pan the map. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `activate()` | Called when the tool becomes the current tool. *untested* |
| void | `deactivate()` | Called when another tool replaces this one. *untested* |
| void | `handle_input(event)` | Receives mouse events while this tool is current. *untested* |
| void | `update(delta)` | Called every frame while this tool is current. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*

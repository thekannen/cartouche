# TerritoryWidget

A helper node attached to each path and region that draws its point handles and its hover outline.

Extends: [Node2D](https://docs.godotengine.org/en/3.0/classes/class_node2d.html) · Script: `scripts/objects/territory_widget.gd`

## Description

A helper node attached to each path and region that draws its point handles and its hover outline. Mods rarely touch it; it is useful for finding which control point is under the pointer.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `territory` |  | The path or region this widget belongs to. *untested* |
| int | `selected_index` | *set in code* | The index of the point under the pointer, or -1. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| bool | `is_selected()` | Returns whether the owning object is selected. *untested* |
| bool | `is_highlighted()` | Returns whether the owning object is highlighted. *untested* |
| int | `get_selected_point()` | Returns the index of the point under the pointer. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*

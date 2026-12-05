# Cache

An autoload that keeps the paint brush textures and a few shared interface icons.

Extends: [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) · Script: `scripts/cache.gd` · Node: `/root/cache`

## Description

An autoload that keeps the paint brush textures and a few shared interface icons. Mods read it to list the brush images available to the paint tools.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `brush_paths` | `[ "res://brushes/soft_circle.wonderdraft_image", "res://bru…` | Resource paths of the built-in and user brush images. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `brushes` | `[]` | The loaded brush textures, in the same order as brush_paths. *untested* |

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `collapse_show_icon` | *set in code* | Icon for an expandable section that is closed. *untested* |
| `collapse_hide_icon` | *set in code* | Icon for an expandable section that is open. *untested* |
| `gradient_line` | *set in code* | The gradient texture used for line previews. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*

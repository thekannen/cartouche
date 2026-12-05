# WarlockPanel

The panel for the multi-step map generator that creates a landmass from a painted shape and then fills it with ground colour, mountains, trees and settlements.

Extends: [VBoxContainer](https://docs.godotengine.org/en/3.0/classes/class_vboxcontainer.html) · Script: `scripts/ui/warlock_panel.gd`

## Description

The panel for the multi-step map generator that creates a landmass from a painted shape and then fills it with ground colour, mountains, trees and settlements. Mods that generate whole maps can use its helpers, such as the point tests, and its signals.

## Signals

| Signal | Description |
| --- | --- |
| `generate_finished()` | Emitted when a background generation step has finished. *untested* |
| `landmass_captured(image)` | Emitted with an Image when the landmass picture has been captured. *untested* |
| `coast_captured(image)` | Emitted with an Image when the coastline picture has been captured. *untested* |

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `page_1` (onready) | `$Page1` | The first page of the panel, for drawing the landmass. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `page_2` (onready) | `$Page2` | The second page of the panel, for choosing what to generate. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `brush_size` (onready) | `$Page1/Size_Spin_Slider` | The brush size slider on the first page. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `ground_gradient_w` (onready) | `$Page2/Ground_Gradient` | The gradient editor for the ground colours. *untested* |
| [CheckBox](https://docs.godotengine.org/en/3.0/classes/class_checkbox.html) | `coastlines_checkbox` (onready) | `$Page2/Coastlines_Checkbox` | The checkbox that includes coastlines. *untested* |
| [CheckBox](https://docs.godotengine.org/en/3.0/classes/class_checkbox.html) | `ground_checkbox` (onready) | `$Page2/Ground_Checkbox` | The checkbox that includes ground colours. *untested* |
| [CheckBox](https://docs.godotengine.org/en/3.0/classes/class_checkbox.html) | `mountains_checkbox` (onready) | `$Page2/Mountains_Checkbox` | The checkbox that includes mountains. *untested* |
| [CheckBox](https://docs.godotengine.org/en/3.0/classes/class_checkbox.html) | `forests_checkbox` (onready) | `$Page2/Forests_Checkbox` | The checkbox that includes forests. *untested* |
| [CheckBox](https://docs.godotengine.org/en/3.0/classes/class_checkbox.html) | `settlements_checkbox` (onready) | `$Page2/Settlements_Checkbox` | The checkbox that includes settlements. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `mountain_slider` (onready) | `$Page2/Mountain_Slider` | The mountain amount slider. *untested* |
| [Control](https://docs.godotengine.org/en/3.0/classes/class_control.html) | `tree_slider` (onready) | `$Page2/Tree_Slider` | The tree amount slider. *untested* |
| [Texture](https://docs.godotengine.org/en/3.0/classes/class_texture.html) | `path_texture` (onready) | *set at start-up* | The texture used for generated river-like paths. *untested* |
| bool | `landmass_created` | `false` | Whether a landmass has been created from the painted shape. *untested* |
| bool | `advanced_pressed` | `false` | Whether the advanced options are shown. *untested* |
| [Image](https://docs.godotengine.org/en/3.0/classes/class_image.html) | `blue_noise_image` |  | The blue noise picture used to spread points evenly. *untested* |
| [BitMap](https://docs.godotengine.org/en/3.0/classes/class_bitmap.html) | `bitmap` |  | The land and water bitmap of the generated landmass. *untested* |
| [Object](https://docs.godotengine.org/en/3.0/classes/class_object.html) | `noise` | *set in code* | The noise generator used for the landmass outline. *untested* |
| [Object](https://docs.godotengine.org/en/3.0/classes/class_object.html) | `fractal_noise` | *set in code* | The fractal noise generator used for the landmass outline. *untested* |
| [Object](https://docs.godotengine.org/en/3.0/classes/class_object.html) | `smooth_noise` | *set in code* | The gentler noise generator used for smoothing. *untested* |
| [Object](https://docs.godotengine.org/en/3.0/classes/class_object.html) | `smooth_fractal_noise` | *set in code* | The gentler fractal noise generator used for smoothing. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `outlines` |  | The coastline outlines of the generated land. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `polygons` |  | The triangulated polygons of the generated land. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `interiors` |  | The inland areas of the generated land. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `interior_points` |  | Sample points inside the land. *untested* |
| [AStar](https://docs.godotengine.org/en/3.0/classes/class_astar.html) | `astar` |  | The path finder over the land points. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `mountains` |  | The generated mountain positions. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `ridges` |  | The generated mountain ridge lines. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `occupied` |  | Places already taken by generated objects. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `cities` |  | The generated settlement positions. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `city_ids` |  | The identifiers of the generated settlements. *untested* |
| [Gradient](https://docs.godotengine.org/en/3.0/classes/class_gradient.html) | `ground_gradient` | *set in code* | The colour gradient used to colour the ground. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `mountain_sprites` | `[]` | The mountain sprites that may be placed. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `tree_sprites` | `[]` | The tree sprites that may be placed. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `hill_sprites` | `[]` | The hill sprites that may be placed. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `city_sprites` | `[]` | The settlement sprites that may be placed. *untested* |

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `pattern_enums` | `[Image.GENERATE_MODE_UNIFORM, Image.GENERATE_MODE_CONTINENT…` | The generation modes in the order of the pattern list. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `init()` | Sets up the panel's controls, noise and sprite sets. *untested* |
| void | `on_show()` | Called by the editor each time the panel is shown for its tool. *untested* |
| void | `generate_landmass()` | Creates the landmass and its outlines from the painted shape. *untested* |
| void | `capture_landmass()` | Captures a picture of the landmass and emits landmass_captured with it. *untested* |
| void | `capture_coast()` | Captures a picture of the coastline and emits coast_captured with it. *untested* |
| void | `generate_ground()` | Colours the ground of the generated landmass. *untested* |
| float | `perlin(x)` | Returns a noise value for the given position. *untested* |
| float | `smooth_perlin(x)` | Returns a gentler noise value for the given position. *untested* |
| [PoolVector2Array](https://docs.godotengine.org/en/3.0/classes/class_poolvector2array.html) | `noisify(points, scale)` | Returns a copy of a line with noise added to its points. *untested* |
| [PoolVector2Array](https://docs.godotengine.org/en/3.0/classes/class_poolvector2array.html) | `noisify2(points, scale)` | Returns a copy of a line with a second style of noise added to its points. *untested* |
| [PoolVector2Array](https://docs.godotengine.org/en/3.0/classes/class_poolvector2array.html) | `subdivide(points, distance)` | Returns a line with extra points added so that none are farther apart than the given distance. *untested* |
| [PoolVector2Array](https://docs.godotengine.org/en/3.0/classes/class_poolvector2array.html) | `smooth_line_chaikin(points, tension, iterations, loop)` | Returns a smoothed copy of a line, optionally treating it as a closed loop. *untested* |
| void | `generate_mountains()` | Places generated mountains on the land. *untested* |
| void | `generate_trees()` | Places generated trees on the land. *untested* |
| void | `generate_isolated()` | Places generated hills and other standalone objects on the land. *untested* |
| void | `generate_civilization()` | Places generated settlements on the land. *untested* |
| void | `set_sprite_brush(category, set)` | Points the symbol brush at a whole sprite set of the given category. *untested* |
| void | `set_sprite_brush_symbol(set, index)` | Points the symbol brush at one symbol of a set, by index. *untested* |
| bool | `is_point_inside_landmass(point)` | Returns whether a point lies on the generated land. *untested* |
| bool | `is_point_inside_mountain(point)` | Returns whether a point lies on a generated mountain. *untested* |
| bool | `is_point_inside_mountain_area(point)` | Returns whether a point lies in a generated mountain region. *untested* |
| bool | `is_point_near_cities(point)` | Returns whether a point is close to a generated settlement. *untested* |
| void | `forward_sprite_data(data)` | Passes a symbol's data dictionary to the symbol brush so it draws as that symbol should. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*

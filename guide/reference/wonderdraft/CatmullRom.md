# CatmullRom

A Catmull-Rom spline segment through four control points, with an adjustable alpha.

Extends: (none) · Script: `scripts/splines/catmull_rom.gd`

## Description

A Catmull-Rom spline segment through four control points, with an adjustable alpha. Paths and rivers use it to smooth their lines; a mod can use it to sample smooth curves.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `p0` |  | First control point, before the segment. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `p1` |  | Start of the curved segment. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `p2` |  | End of the curved segment. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `p3` |  | Last control point, after the segment. *untested* |
| float | `t0` |  | Parameter value at p0. *untested* |
| float | `t1` |  | Parameter value at p1. *untested* |
| float | `t2` |  | Parameter value at p2. *untested* |
| float | `t3` |  | Parameter value at p3. *untested* |
| float | `alpha` | `0.5` | Curve type: 0 is uniform, 0.5 centripetal, 1 chordal. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `set(p0, p1, p2, p3)` | Sets the four control points and updates the parameter values. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `get(t)` | Returns the point on the segment at t, where 0 is p1 and 1 is p2. *untested* |
| float | `calculate_t(t, a, b)` | Returns the parameter value for point b given the value at point a. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*

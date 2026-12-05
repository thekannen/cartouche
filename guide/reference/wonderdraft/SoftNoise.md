# SoftNoise

A noise generator script with an inner class, SoftNoise, offering value, Perlin and simplex noise for a given seed.

Extends: (none) · Script: `scripts/noise/soft_noise.gd`

## Description

A noise generator script with an inner class, SoftNoise, offering value, Perlin and simplex noise for a given seed. The brush helpers in Common use it to roughen edges. Mods can create one for their own noise.

## Inner classes

### SoftNoise.SoftNoise

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `perm` | `[]` | Permutation table used by the gradient noise functions. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `gx` | `[]` | Gradient table for the x direction. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `gy` | `[]` | Gradient table for the y direction. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `permGradIndex3D` | `[]` | Gradient index table for 3D noise. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `gradients2D` | *set in code* | Gradient vectors for 2D noise. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `gradients3D` | *set in code* | Gradient vectors for 3D noise. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `gradients4D` | *set in code* | Gradient vectors for 4D noise. *untested* |

#### Constants

| Name | Value | Description |
| --- | --- | --- |
| `STRETCH_CONSTANT_2D` | *set in code* | Skew factor for 2D simplex noise. *untested* |
| `SQUISH_CONSTANT_2D` | `0.366025403784439` | Unskew factor for 2D simplex noise. *untested* |
| `STRETCH_CONSTANT_3D` | *set in code* | Skew factor for 3D simplex noise. *untested* |
| `SQUISH_CONSTANT_3D` | *set in code* | Unskew factor for 3D simplex noise. *untested* |
| `STRETCH_CONSTANT_4D` | *set in code* | Skew factor for 4D simplex noise. *untested* |
| `SQUISH_CONSTANT_4D` | `0.309016994374947` | Unskew factor for 4D simplex noise. *untested* |
| `NORM_CONSTANT_2D` | `47` | Scaling factor for 2D simplex noise. *untested* |
| `NORM_CONSTANT_3D` | `103` | Scaling factor for 3D simplex noise. *untested* |
| `NORM_CONSTANT_4D` | `30` | Scaling factor for 4D simplex noise. *untested* |
| `DEFAULT_SEED` | `0` | The seed used when none is given. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| float | `simple_noise1d(var x)` | Returns smooth 1D noise at x. *untested* |
| float | `simple_noise2d(var x, var y)` | Returns smooth 2D noise at x and y. *untested* |
| float | `cosineInterpolation(var v1, var v2, var mu)` | Returns a cosine-eased blend between two values. *untested* |
| float | `linearInterpolation(var v1, var v2, var mu)` | Returns a straight blend between two values. *untested* |
| float | `value_noise2d(var x, var y)` | Returns 2D value noise at x and y. *untested* |
| void | `generateTable(var _seed)` | Rebuilds the noise tables for a seed. *untested* |
| float | `perlin_noise2d(var x, var y)` | Returns 2D Perlin noise at x and y. *untested* |
| float | `openSimplex2D(var x, var y)` | Returns 2D simplex noise at x and y. *untested* |
| float | `openSimplex3D(var x, var y, var z)` | Returns 3D simplex noise at x, y and z. *untested* |
| float | `openSimplex4D(var x, var y, var z, var w)` | Returns 4D simplex noise at x, y, z and w. *untested* |
| float | `extrapolate2d(var xsb, var ysb, var dx, var dy)` | Internal helper for 2D simplex noise. *untested* |
| float | `extrapolate3d(var xsb, var ysb, var zsb, var dx, var dy, var dz)` | Internal helper for 3D simplex noise. *untested* |
| float | `extrapolate4d(var xsb, var ysb, var zsb, var wsb, var dx, var dy, var dz, var dw)` | Internal helper for 4D simplex noise. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*

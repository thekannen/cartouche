# Exporting an image

Save the user's map as a PNG from your mod, using Wonderdraft's own export.

## The export dialog does the work

```gdscript
func export_png(path):
	var g = get_node("/root/global")
	if g.is_exporting or g.is_saving or not has_node("/root/Editor/Export_Dialog"):
		return false
	var dialog = get_node("/root/Editor/Export_Dialog")
	dialog.image_type = 0
	dialog.image_format = 0
	dialog.open_folder = false
	dialog.emit_signal("file_selected", path)
	return true
```

Wonderdraft's [ExportDialog](../reference/wonderdraft/ExportDialog.md)
keeps the export settings in its own properties. Picking a file in it emits
`file_selected(path)`, and Wonderdraft saves the whole map at full size to
that file. Your mod emits the same signal with a path of its own.

| Property | Values |
| --- | --- |
| `image_type` | 0 normal, 1 upscaled 2x, 2 multiplane, 3 heightmap |
| `image_format` | 0 PNG, 1 JPEG, 2 WEBP |
| `image_quality` | quality for JPEG and WEBP |
| `open_folder` | `true` opens the folder afterwards; leave it `false` |

The export runs while `global.is_exporting` is `true`. It records no undo
step and doesn't change the map.

> **Note:** Your mod changes the user's export settings when it sets these
> properties. Note the old values first and put them back once
> `is_exporting` is `false` again, or use the values the user chose.

> **Note:** Ask the user where to save, or save inside your data folder.
> Never overwrite a file the user didn't choose.

## Try it

This saves the open map as `my-map.png` in your mod's data folder. Connect it to
a button, as
[Make it your own](../getting-started/make-it-your-own.md#3-put-a-tutorials-code-to-work)
shows. `_data_dir` comes from [Saving mod data](saving-mod-data.md):

```gdscript
func _on_export():
	if get_node("/root/global").canvas == null:
		print("my-mod: open a map first")
		return
	if not export_png(_data_dir + "/my-map.png"):
		print("my-mod: Wonderdraft is busy; try again")
```

To find the picture after a development run, press **Open test logs** on
Cartouche's **Developer** page, then open `data` and the folder with your mod's
id. Copy it out if you want to keep it: old runs are deleted.

## What is allowed

This exports **the user's own map, from their own copy of Wonderdraft**,
the same as its File menu does. That is fine. It is not a way around
owning Wonderdraft, and a mod must never:

- read Wonderdraft's built-in textures, symbols or other art out of its
  pack, or save them;
- render or export maps for people who don't have Wonderdraft.

See [Rules for mods](../getting-started/rules.md).

Verified in Wonderdraft 1.1.8.2 on 2026-11-30: emitting `file_selected`
with a path rendered a 1920 x 1080 map to a 3.7 MB PNG in about 1.2 s,
with `is_exporting` set meanwhile; the settings properties as listed. This
exact code, run from a mod, is untested.

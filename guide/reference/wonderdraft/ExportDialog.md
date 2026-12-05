# ExportDialog

The file dialog used to export the map as an image.

Extends: [FileDialog](https://docs.godotengine.org/en/3.0/classes/class_filedialog.html) · Script: `scripts/ui/export_dialog.gd` · Node: `/root/Editor/Export_Dialog`

## Description

The file dialog used to export the map as an image. It keeps the chosen export type, format and quality, and a mod can read them or open the native save dialog.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| int | `image_type` | `0` | The kind of image to export. *untested* |
| int | `image_format` | `0` | The file format chosen for the export. *untested* |
| int | `image_quality` | `90` | The compression quality for lossy formats. *untested* |
| bool | `open_folder` | `false` | Whether to open the folder after exporting. *untested* |
| bool | `export_trace` | `false` | Whether the trace image is included in the export. *untested* |
| bool | `is_exporting` | `false` | True while an export is in progress. *untested* |
| float | `zoom` | `1.0` | The zoom factor applied to the exported image. *untested* |

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `WIN_PNG_FILTER` | `"PNG (*.png)\|*.png\|"` | File filter text for PNG on Windows. *untested* |
| `WIN_JPG_FILTER` | `"JPEG (*.jpg, *.jpeg)\|*.jpg;*.jpeg\|"` | File filter text for JPEG on Windows. *untested* |
| `WIN_WEBP_FILTER` | `"WEBP (*.webp)\|*.webp\|"` | File filter text for WEBP on Windows. *untested* |
| `OSX_PNG_FILTER` | `"png"` | File filter text for PNG on macOS. *untested* |
| `OSX_JPG_FILTER` | `"jpg"` | File filter text for JPEG on macOS. *untested* |
| `OSX_WEBP_FILTER` | `"webp"` | File filter text for WEBP on macOS. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `show_native_dialog()` | Opens the operating system's save dialog for the export. *untested* |
| void | `export_switch(path)` | Exports the map to the given path using the image type chosen in the dialog. *untested* |
| void | `export_image(path)` | Exports the map as a single image file at the given path. *untested* |
| void | `export_multiplane(path)` | Exports the map as separate layer images for the given path. *untested* |
| void | `export_heightmap(path)` | Exports a greyscale land-height image of the map to the given path. *untested* |

## Notes

Tutorials: [Exporting an image](../../tutorials/exporting-an-image.md).

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*

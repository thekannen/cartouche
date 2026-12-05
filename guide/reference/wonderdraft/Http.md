# Http

The HTTP request node that checks once a day for a newer game version and drives the update button in the editor.

Extends: [HTTPRequest](https://docs.godotengine.org/en/3.0/classes/class_httprequest.html) · Script: `scripts/web/http.gd`

## Description

The HTTP request node that checks once a day for a newer game version and drives the update button in the editor. It is reachable as the http property of Global.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `update_url` |  | The address of the page to open for updating. *untested* |

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `x` | `"aHR0cHM6Ly93d3cuZ29vZ2xlYXBpcy5jb20vYmxvZ2dlc"` | Internal constant used by the update check. *untested* |
| `y` | `"i92My9ibG9ncy8xMjQ4ODI4NzEwNTY5MDMwOTEyL3BhZ2"` | Internal constant used by the update check. *untested* |
| `z` | `"VzLzc2MzQyNjM3NTAwMTkyNTg4ODY/a2V5PUFJemFTeUQ"` | Internal constant used by the update check. *untested* |
| `w` | `"1YWhmZFVGRHJ6MVhzUVJyZFZXMkFjUE4tNFlNb2l6RQ=="` | Internal constant used by the update check. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `check_for_updates()` | Asks the update service for the latest version if it was not checked today. *untested* |
| void | `set_update_button()` | Updates the editor's update button to show whether a newer version exists. *untested* |
| void | `set_update_button_error()` | Sets the update button to show that the check failed. *untested* |
| void | `on_update()` | Runs when the update button is pressed. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*

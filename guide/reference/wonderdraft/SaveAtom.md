# SaveAtom

A short-lived node that writes the map to a file on a worker thread, shows the save indicator, and reports any error.

Extends: [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) · Script: `scripts/save/save_atom.gd`

## Description

A short-lived node that writes the map to a file on a worker thread, shows the save indicator, and reports any error. It is created by SaveSystem.save and frees itself when done.

## Signals

| Signal | Description |
| --- | --- |
| `save_finished()` | Emitted when the file has been written, with the error code of the write. *untested* |

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*

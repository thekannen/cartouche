# Wonderdraft classes

The parts of Wonderdraft a mod can work with, with their signals, properties and methods, grouped by what they do.

Wonderdraft is not built for mods: these are its own classes, and names can change in any update. Prefer the members described here. Wonderdraft's internals (names starting with `_`) are left out. See [Surviving Wonderdraft updates](../../tutorials/surviving-wonderdraft-updates.md).

## Editor and UI

- [AreaCreatorDialog](AreaCreatorDialog.md): The dialog for creating a detail map from a chosen rectangle of the current map.
- [AssetsDialog](AssetsDialog.md): The dialog that lists the default and custom asset packs and lets the user switch them on or off for the open map.
- [BoxPanel](BoxPanel.md): The side panel for the box tool, shown when the box tool is active.
- [CanvasContainer](CanvasContainer.md): The view onto the map: it owns the camera, zoom levels, panning and edge scrolling, and forwards input to the canvas.
- [ColorDialog](ColorDialog.md): A shared colour-picker dialog.
- [ContextualPanel](ContextualPanel.md): The side panel that holds one settings panel per tool, plus the effects and layers panels.
- [Cursor](Cursor.md): The brush cursor that follows the mouse over the map.
- [Editor](Editor.md): The root of the editor interface: menu bar, toolbar, side panel, map view and every dialog.
- [EraseFreshwaterPanel](EraseFreshwaterPanel.md): The side panel for the freshwater eraser, with a single brush size slider.
- [EraseLandmassPanel](EraseLandmassPanel.md): The side panel for the landmass eraser, with a single brush size slider.
- [ErrorDialog](ErrorDialog.md): A dialog that shows an error with a short description and details.
- [ExportDialog](ExportDialog.md): The file dialog used to export the map as an image.
- [ExportOptionsDialog](ExportOptionsDialog.md): The dialog where the user picks the export type, format, quality and extras before choosing a file.
- [FileSelector](FileSelector.md): A small control with a path display and Select and Clear buttons, used where a panel asks for an image file.
- [FramePanel](FramePanel.md): The side panel for the map frame: enable switch, tint, size and style list.
- [FreshwaterBrushPanel](FreshwaterBrushPanel.md): The side panel for the freshwater brush, with size and roughness sliders.
- [FxPanel](FxPanel.md): The Map Effects panel: water and ground textures, vignette, coastline styling, freshwater colours and colour grading.
- [GenerateProgressPopup](GenerateProgressPopup.md): The popup with a progress bar and a random message that shows while land or territories are being generated.
- [GridPanel](GridPanel.md): The side panel for the map grid: pattern, layer, cell size, line width and colour.
- [GroundColorButton](GroundColorButton.md): A colour swatch in the ground and water colour palettes.
- [GroundColorContainer](GroundColorContainer.md): The grid that holds the colour swatches of a ground or water palette and lets them be dragged into a new order.
- [GroundColorEraserButton](GroundColorEraserButton.md): The eraser entry in a ground or water palette.
- [GroundColorPanel](GroundColorPanel.md): The side panel for the ground colour brush: brush shape, size, opacity, velocity, a colour palette and the layer filters.
- [HelpDialog](HelpDialog.md): The help window that lists the tool help text.
- [InspectDialog](InspectDialog.md): A window that shows a description and a block of text, used for inspecting details.
- [LabelPanel](LabelPanel.md): The side panel for the label tool: font, size, colours, outline, glow, alignment, curvature, layer, presets and a name generator.
- [LakePanel](LakePanel.md): The side panel for the lake tool, with brush size, roughness and detail sliders.
- [LandmassLassoPanel](LandmassLassoPanel.md): The side panel for the landmass lasso, with buttons to fill, erase, cut, copy, paste and mirror the lassoed area.
- [LayersPanel](LayersPanel.md): The Symbol Layers panel: a switch that enables layers and a row of visibility, lock and name controls for each.
- [LoadingBar](LoadingBar.md): The popup with a label and progress bar shown while the game loads or converts something.
- [MagicLandmassPanel](MagicLandmassPanel.md): The side panel for the raise landmass brush, with size and roughness sliders.
- [MeasuringPanel](MeasuringPanel.md): The side panel for the measuring tool: line colour, tick interval, scale use and area measuring.
- [MoveSpritePanel](MoveSpritePanel.md): The side panel for the select and move tool for symbols, trees and mountains.
- [NamingDialog](NamingDialog.md): A dialog with one text box for naming something.
- [NewMapDialog](NewMapDialog.md): The dialog for starting a new map: size, template, theme and asset packs.
- [NewsDialog](NewsDialog.md): A window showing a description and a text block, used for community links.
- [PaintLandmassPanel](PaintLandmassPanel.md): The side panel for the landmass painting brush, with a single brush size slider.
- [PathPanel](PathPanel.md): The side panel for the path tool and for editing existing paths: colour, width, roughness, style list and the in-front switch.
- [PathStyleRadio](PathStyleRadio.md): A radio button in the path and territory style lists.
- [PreferencesDialog](PreferencesDialog.md): The preferences window with general, interface and hotkey settings and UI skins.
- [QuitSaveDialog](QuitSaveDialog.md): The dialog that asks whether to save, discard or cancel when closing a map with unsaved changes.
- [ResizeMapDialog](ResizeMapDialog.md): The dialog for changing the map's size, with an anchor grid and a choice between scaling and extending.
- [RiverPanel](RiverPanel.md): The side panel for the river tool, with size, roughness, meander distance and a fade-in switch.
- [RotationSpinSlider](RotationSpinSlider.md): A spin slider for angles with a reset button that returns the value to zero.
- [SaveIndicator](SaveIndicator.md): The small panel that shows a spinner, then a check mark or error mark, while a map saves.
- [ScaleCreatorPanel](ScaleCreatorPanel.md): The side panel for the scale bar: size, segments, colours, number display, font and the Create and Delete buttons.
- [SpinSlider](SpinSlider.md): A slider paired with a number box that stay in sync.
- [SpriteButton](SpriteButton.md): A button in the symbol panel that selects a symbol or symbol set for the brush, with a highlight and optional custom-colour preview.
- [SpriteEraserPanel](SpriteEraserPanel.md): The side panel for the symbol eraser, with a brush size slider and filters for symbols, trees and mountains.
- [SpritePanel](SpritePanel.md): The side panel for placing symbols, trees and mountains: the picker grid, scale, rotation, set filter, search, layer, custom colours and spray options.
- [TerritoryPanel](TerritoryPanel.md): The side panel for the region (territory) tool: colour, border style, width, sorting, inner opacity and smoothing.
- [ThemeDialog](ThemeDialog.md): The dialog for applying a map theme, with checkboxes for which parts of the theme to apply.
- [TracePanel](TracePanel.md): The side panel for the trace image: file choice, scale, opacity, rotation, blend mode and draw order.
- [UpdateDialog](UpdateDialog.md): The dialog that tells the user a newer version is available and links to it.
- [WarlockPanel](WarlockPanel.md): The panel for the multi-step map generator that creates a landmass from a painted shape and then fills it with ground colour, mountains, trees and settlements.
- [WarningDialog](WarningDialog.md): A dialog that shows a warning message with an OK button or Yes and No buttons.
- [WaterColorPanel](WaterColorPanel.md): The side panel for the water colour brush: brush shape, size, opacity, velocity and a colour palette.
- [WaterPanel](WaterPanel.md): The Water panel: hue, saturation, value, stain amount, random mirroring and random offsets of the water texture.
- [WelcomeDialog](WelcomeDialog.md): The first-run welcome window with an OK button.
- [WindrosePanel](WindrosePanel.md): The side panel for the compass rose: colour, number of directions, width, radii, fade and circles.
- [WizardPanel](WizardPanel.md): The Land Wizard panel that generates a landmass from a pattern, roughness, detail, water level and an optional seed.
- [ZoomDialog](ZoomDialog.md): A dialog with one number box for setting the map zoom as a percentage.

## World and map

- [Canvas](Canvas.md): The map itself: it holds every layer (water, land, paths, symbols, regions, labels, overlay), a reference to every tool, and the undo history.
- [Landmass](Landmass.md): The land layer of the map: a sprite that shades land, coast and freshwater from a mask image and a ground-colour image.
- [Water](Water.md): The ocean layer of the map: a sprite that draws the water texture with hue, saturation, value and stain settings, plus an optional painted tint.

## Tools

- [BoxTool](BoxTool.md): The tool that places, selects, moves, resizes and deletes decorative boxes, the nine-patch panels that sit on the map's box layer.
- [DrawPath](DrawPath.md): The path drawing tool and the owner of every path on the map.
- [EraseFreshwater](EraseFreshwater.md): The brush that removes rivers and lakes from the land mask.
- [EraseLandmass](EraseLandmass.md): The brush that removes land, turning it back into water.
- [FrameTool](FrameTool.md): Controls the decorative frame drawn around the edge of the map.
- [FreshwaterBrush](FreshwaterBrush.md): The brush that paints rivers and lakes into the land mask's freshwater channel, and removes them while a modifier key is held.
- [GridTool](GridTool.md): Draws and manages the map's grid, which can be square or hexagonal in either orientation.
- [LabelTool](LabelTool.md): The label tool and the container for every label on the map.
- [LakeTool](LakeTool.md): The lake stamp tool: it previews a random lake shape under the cursor and, on a click, blends it into the freshwater channel of the land mask.
- [LandmassBrush](LandmassBrush.md): The shared base for the land brushes: it tracks the brush image and size, the held button and the pointer path, and calls paint every frame while painting.
- [LandmassLasso](LandmassLasso.md): The lasso tool for selecting an area of land, then filling, erasing, cutting, copying, pasting, mirroring, moving, resizing or rotating it.
- [MeasuringTool](MeasuringTool.md): The ruler: the user clicks points on the map and it shows the length, or the enclosed area, in pixels or in map scale units.
- [MoveLabel](MoveLabel.md): The label select-and-move tool.
- [MovePath](MovePath.md): The path select-and-edit tool.
- [MoveSprite](MoveSprite.md): The symbol select-and-edit tool.
- [MoveWindrose](MoveWindrose.md): The windrose select-and-move tool.
- [PaintGround](PaintGround.md): The ground colour brush, which paints or erases colour in the land's ground image and can also recolour or resample the symbols under it.
- [PaintLandmass](PaintLandmass.md): The brush that paints land onto the map.
- [PaintWater](PaintWater.md): The water colour brush, which paints or erases a tint on the ocean layer.
- [PanTool](PanTool.md): The pan tool, the editor's default tool.
- [RaiseLandmass](RaiseLandmass.md): The Raise and Lower brush, which roughens the coast by growing or eroding land near the water level.
- [Rasterizer](Rasterizer.md): A viewport used to draw shapes off-screen so their pixels can be read back as an image.
- [RiverTool](RiverTool.md): The tool that draws rivers as meandering freshwater lines with a fading source.
- [ScaleCreator](ScaleCreator.md): The tool that places the map's scale bar and holds the settings for it.
- [SelectedArea](SelectedArea.md): A drag-box overlay used to choose a rectangle of the map, such as the area for a detail map.
- [SpriteBrush](SpriteBrush.md): The symbol brush: places terrain symbols such as trees and buildings, singly or by spraying, and owns the registry of every placed symbol by id.
- [SpriteEraser](SpriteEraser.md): The symbol eraser: removes placed symbols under a circular cursor and records the stroke as one undo step.
- [TerritoryTool](TerritoryTool.md): The tool for drawing and editing regions (territories), the coloured, bordered areas that can snap to coastlines.
- [TraceTool](TraceTool.md): The tool that shows a reference image over the map for tracing.
- [WindroseTool](WindroseTool.md): The tool that places compass roses.

## Map objects

- [CatmullRom](CatmullRom.md): A Catmull-Rom spline segment through four control points, with an adjustable alpha.
- [LandSprite](LandSprite.md): A symbol placed on the map: a node holding one texture with its radius, layer, colours and outline.
- [PathV2](PathV2.md): A drawn path on the map: a textured, wobbly line made from a list of points.
- [Scale](Scale.md): One scale bar placed on the map, built from boxes, divider lines, numbers and a units label.
- [Territory](Territory.md): A region outline with a translucent fill, drawn from a list of points with optional corner smoothing.
- [TerritoryWidget](TerritoryWidget.md): A helper node attached to each path and region that draws its point handles and its hover outline.
- [Windrose](Windrose.md): One compass rose placed on the map, drawn as lines, circles and a fade.

## Undo

- [History](History.md): The undo stack for a map, reached as canvas.history; it is a plain object, not a node in the scene tree.
- [SerializedSprite](SerializedSprite.md): A resource that captures one symbol's state so that undo can recreate it.

## Saving and export

- [PckDirectory](PckDirectory.md): A read-only stand-in for Godot's Directory that lists the folders inside Wonderdraft's pack files, which Wonderdraft uses to find its built-in asset folders.
- [SaveAtom](SaveAtom.md): A short-lived node that writes the map to a file on a worker thread, shows the save indicator, and reports any error.
- [SaveSystem](SaveSystem.md): Static functions that save and load map files and upgrade older save formats.

## Engine and globals

- [Cache](Cache.md): An autoload that keeps the paint brush textures and a few shared interface icons.
- [Common](Common.md): A helper autoload with static functions for loading textures and name lists, comparing layer bits, resizing anchors, and blending images.
- [Global](Global.md): The main autoload singleton holding editor-wide state: the open map's path and size, the loaded asset tables, preferences, and the references to the editor, canvas and cursor.
- [Http](Http.md): The HTTP request node that checks once a day for a newer game version and drives the update button in the editor.
- [SoftNoise](SoftNoise.md): A noise generator script with an inner class, SoftNoise, offering value, Perlin and simplex noise for a given seed.

*Generated from Wonderdraft 1.1.8.2.*

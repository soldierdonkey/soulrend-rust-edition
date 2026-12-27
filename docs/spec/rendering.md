# rendering

## Summary

Everything is drawn with wgpu onto a fixed canvas, which is then scaled to the window. `render` makes the textures and draws scenes, creatures, windows and text, and needs no window to do it.

## Decisions

- The Engine row in [decisions](../decisions.md#decisions).
- The 2D drawing row in [decisions](../decisions.md#decisions).
- The Text row in [decisions](../decisions.md#decisions).
- The Canvas row in [decisions](../decisions.md#decisions).
- The Camera row in [decisions](../decisions.md#decisions).
- The Scale row in [decisions](../decisions.md#decisions).

## Model

- **`Gpu`** (`render`): the graphics device and its queue.
- **`Painter`** (`render`): what everything is drawn with, made once from a `Gpu`: the shader, and the letters made so far. It makes each **`Sprite`**, a texture that can be drawn.
- **`Canvas`** (`render`): one picture being drawn onto a texture.
- **`WindowSurface`** (`render`): the part of a window that is drawn on.
- **`Pixels`** (`render`): an image in memory, decoded from a PNG or read back from a texture. It can be encoded as a PNG.
- **The sprite registry** (`render`): `Registry<Sprite>` in `game/crates/render/src/sprites.rs`.
- **`Font`** (`render`): the one font, read from the embedded file the first time it is used.
- **`Palette`** (`data`): `colors`, and `thresholds` from bright to dark.
- **`Color`** (`render`): red, green, blue and alpha, each from 0 to 1. A drawn colour becomes bytes by dropping the fraction, not rounding.
- Scenes, creatures, windows and text are drawn from `sim` and `data` types, and nothing about them is kept.

## Behaviour

### The canvas

A 1920x1080 texture. The window shows it scaled by the largest factor that fits, centred, with black bars. The canvas and every sprite are drawn with nearest filtering, so pixels keep their hard edges. The canvas is drawn by the same code whether a window shows it or a test reads it back.

A block is `TILE_SIZE` canvas pixels, and that is 32, so the view is 60 x 33.75 blocks (the Scale row in [decisions](../decisions.md#decisions)).

### The graphics device

`Gpu::headless` opens the device with no window, and `Gpu::with_surface` opens it with the surface that shows a window. It uses Metal on macOS, Vulkan on Linux, and Vulkan or DirectX 12 on Windows, where Vulkan comes first for the same kind of GPU. When there is no graphics adapter, neither a GPU nor a software driver, both return an error that says so.

If wgpu reports that the device was lost, the game stops with a message. On Metal it doesn't report a GPU that timed out or crashed.

### The 2D layer

`Canvas` takes sprites (which can be mirrored left to right, and then rotated), solid rectangles, lines and text, and draws them in the order they were given, onto whichever texture it is handed. `game` draws through it and never calls wgpu to draw.

A pixel is covered when its centre is inside a shape, and edges aren't smoothed. Something half transparent is mixed with what is under it, and an opaque canvas stays opaque. Colours are mixed as the numbers they are stored as, since no texture has an sRGB format. `Gpu::read` returns the pixels of what was drawn.

### The window

`WindowSurface` shows a picture in the window. Its format isn't sRGB either, so colours are the same numbers as on the canvas. On macOS they go to the display unconverted, so a wide-gamut screen shows them more vivid than an image viewer shows a saved PNG. If the surface is lost it is made again, and one frame isn't shown. Pictures are shown at the display's pace (vsync, the present mode `Fifo`). With `--no-vsync` they are shown as they come, by `Immediate`, or by `Mailbox` where there is no `Immediate`. With neither, `Gpu::with_surface` returns an error. What the window does is in [main-loop](main-loop.md#window-and-input).

### The camera

`draw_scene(canvas, scene, centre)` shows the part of the map around `centre`, in blocks. The view is clamped to the map, so near an edge the centre isn't in the middle. Only tiles in view are drawn. A solid tile whose sprite is missing is drawn as a magenta square, and so is a `Fluid` one, which has no sprite yet. In play the centre is the middle of the player's hitbox, and follows the drawn body where that lags [over a step](kinematics.md#over-a-step), so the view doesn't jump by a block.

`draw_creature(canvas, creature, scene, centre)` draws a creature's body in the same view, when it is given the same `centre`. How a body is drawn is in [kinematics](kinematics.md#drawing), and the weapon in its hand in [items](items.md#a-weapons-sprite). `draw_overlay(canvas, instance, shown, centre, params)` draws the [debug overlay](debug-tools.md#the-overlay) in that view too, around `shown`, the same creatures.

### Sprites

Each PNG is a texture under its key. It can be of any colour type, and a gamma or colour profile in it is ignored.

A modular sprite is baked from layers, later ones over earlier ones. Each pixel of a greyscale layer takes its palette's colour for that brightness (the first threshold it is above, or else the last colour), and is opaque. Brightness is the red channel. A fully transparent pixel is skipped. Layers must be one size.

### Three-patch windows

`draw_3_patch_window(canvas, id, rect)` stretches `<id>/center`, and draws `<id>/corner` four times and `<id>/side` four times, rotated. The border is `border_size` from the three-patch's data file, or the textures' own size if it has none.

### The font

All text is in one font, Soulrend MC, in `game/assets/config/font.ttf`. It is a pixel font on a grid of 8 pixels per em, so font sizes are multiples of 8: at other sizes its letters have soft edges. `draw_line_of_text` draws one plain line, for buttons and prompts. A letter the font lacks is an empty space, half as wide as the font size.

A line of text is measured from its own letters. The width is every letter's step to the next, so it includes the space after the last one. The height is from the lowest pixel to the highest, and `offset_y` from the baseline to the highest. A space counts as a point on the baseline.

fontdue turns each letter into an image, once per size, and `Canvas::text` draws it as part of a sprite. The images are kept in textures of 512x512, and a new one is added when the last is full. A letter too big for 512x512 gets a texture of its own size.

### Rich text

`draw_rich_text` draws lines in the font, wrapped at a width and `text.line_height` apart, over an optional three-patch window. The top-left corner is rounded to the nearest whole canvas pixel, so that every row and column of a letter is the same size. Commands sit between `§` signs: `§color:<name>§`, `§hr:<name>§` (a rule), `§centered§`, `§underline§`, `§strikethrough§`, and `§r§` to reset. A rule on a line of its own is `text.rule_width` wide, or as wide as fits, and one after other text `text.inline_rule_width`. Names are the palette's colour names.

## Interfaces

- **`Gpu::headless`, `Gpu::with_surface`**, then **`Painter::new`**: before anything is drawn.
- **`Painter::target`** makes a texture to draw on, **`Canvas::new`** starts a picture on it, and **`Canvas::finish`** sends the picture. **`Gpu::read`** gives its `Pixels`, and **`Pixels::to_png`** a file with the same numbers in it.
- **`WindowSurface::show`**: once a frame. It returns how long it waited for the display, or `None` if nothing was shown.
- **`sprites::init`** after `data::assets::init`, with the `Painter` that will draw the sprites. **`sprites::get`, `missing`**.
- **`Font::measure_text`**, on `font::get()`: at any time, with no window.
- **`draw_scene`, `draw_creature`, `draw_overlay`, `draw_3_patch_window`, `draw_rich_text`, `draw_line_of_text`**: with the `Canvas` to draw on.

## Tunables

| Key | Where | What it controls | Unit |
| --- | --- | --- | --- |
| `border_size`, `padding` | `game/assets/<namespace>/window/<id>/data.ron` (or `data.json`) | A window's border, and the space inside a tooltip | canvas pixels |
| `text` | [the params file](data.md#the-params-file) | Rich text and the overlay's numbers: the size, the step between lines, and the rules and lines | canvas pixels |
| `tooltip`, `prompts` | same | In [items](items.md#tunables) and [menus](menus.md#tunables) | canvas pixels |
| `TILE_SIZE` | `game/crates/data/src/consts.rs` | A block. A constant ([why](data.md#tunables)) | canvas pixels |

## Edge cases

- **A missing corner, side or center** panics, naming all three.
- **A PNG that doesn't decode** stops the game at start, naming its key.
- **A font that is missing or doesn't decode** stops the game at start, naming its file.
- **A window that can't be drawn to any more** stops the game with a message.

## Deferred

None.

## Rationale

None.

# rendering

## Summary

Everything is drawn with wgpu onto a fixed canvas, which is then scaled to the window. `render` makes the textures and draws scenes, windows and text.

## Decisions

- The Engine row in [decisions](../decisions.md#decisions).
- The 2D drawing row in [decisions](../decisions.md#decisions).
- The Text row in [decisions](../decisions.md#decisions).
- The Canvas row in [decisions](../decisions.md#decisions).
- The Camera row in [decisions](../decisions.md#decisions).

## Model

- **The sprite registry** (`render`): `Registry<Sprite>` in `game/crates/render/src/sprites.rs`.
- **`Font`** (`render`): the one font, read from the embedded file the first time it is used.
- **`Palette`** (`data`): `colors`, and `thresholds` from bright to dark.
- **`Color`** (`render`): red, green, blue and alpha, each from 0 to 1. A drawn colour becomes bytes by dropping the fraction, not rounding.
- Everything else is drawn from `sim` and `data` types and keeps nothing.

## Behaviour

### The canvas

A 1920x1080 render target. The window shows it scaled by the largest factor that fits, centred, with black bars. The canvas and the PNG textures use nearest filtering.

### The camera

`draw_scene(scene, centre)` shows the part of the map around `centre`, in blocks. The view is clamped to the map, so near an edge the centre isn't in the middle. Only tiles in view are drawn. A solid tile whose sprite is missing is drawn as a magenta square.

### Sprites

Each PNG is a texture under its key. It can be of any colour type, and a gamma or colour profile in it is ignored.

A modular sprite is baked from layers, later ones over earlier ones. Each pixel of a greyscale layer takes its palette's colour for that brightness (the first threshold it is above, or else the last colour), and is opaque. Brightness is the red channel. A fully transparent pixel is skipped. Layers must be one size.

### Three-patch windows

`draw_3_patch_window(id, rect)` stretches `<id>/center`, and draws `<id>/corner` four times and `<id>/side` four times, rotated. The border is `border_size` from the three-patch's JSON, or the textures' own size if it has none.

### The font

All text is in one font, Soulrend MC, in `game/assets/config/font.ttf`. It is a pixel font on a grid of 8 pixels per em, drawn with nearest filtering, so font sizes are multiples of 8 to keep its pixels square. `draw_line_of_text` draws one plain line, for buttons and prompts. A letter the font lacks is an empty space, half as wide as the font size.

A line of text is measured from its own letters. The width is every letter's step to the next, so it includes the space after the last one. The height is from the lowest pixel to the highest, and `offset_y` from the baseline to the highest. A space counts as a point on the baseline.

### Rich text

`draw_rich_text` draws lines in the font, wrapped at a width and `LINE_HEIGHT` apart, over an optional three-patch window. The top-left corner is rounded to the nearest whole canvas pixel, so that every row and column of a letter is the same size. Commands sit between `§` signs: `§color:<name>§`, `§hr:<name>§` (a rule), `§centered§`, `§underline§`, `§strikethrough§`, and `§r§` to reset. Names are the palette's colour names.

### The wgpu rewrite (planned)

Rendering moved from macroquad to wgpu; [rendering-wgpu](../todo/rendering-wgpu.md) has what is left to do. The canvas is a wgpu texture, drawn by the same code whether a window shows it or a headless run saves it. What the player sees doesn't change, except that the window is drawn at the display's own resolution.

A small 2D layer in `render` takes sprites (which can be rotated), solid rectangles, lines and text, and draws them in the order they were given, onto whichever texture it is handed. `game` draws through it and never calls wgpu to draw.

The layer is `Canvas`. A pixel is covered when its centre is inside a shape, and edges aren't smoothed. Something half transparent is mixed with what is under it, and an opaque canvas stays opaque. `Gpu::read` returns the pixels of what was drawn, with no window needed.

`Gpu` holds the graphics device and its queue. `Gpu::headless` opens it with no window, and `Gpu::with_surface` opens it with the surface that shows a window. It uses Metal on macOS, Vulkan on Linux, and Vulkan or DirectX 12 on Windows, where Vulkan comes first for the same kind of GPU. When there is no graphics adapter, neither a GPU nor a software driver, both return an error that says so. If the device is lost while running, the game stops with a message.

fontdue turns each letter of the font into an image, once per size, and `Canvas::text` draws it as part of a sprite. The images are kept in textures of 512x512, and a new one is added when the last is full. A letter too big for 512x512 gets a texture of its own size.

`WindowSurface` shows a picture in the window. It uses a format that isn't sRGB, so colours are the same numbers as on the canvas. If the surface is lost it is made again, and one frame isn't shown.

## Interfaces

- **`sprites::init`** after `data::assets::init`, with the `Painter` that will draw the sprites. **`sprites::get`, `missing`**.
- **`Font::measure_text`**, on `font::get()`: at any time, with no window.
- **`draw_scene`, `draw_3_patch_window`, `draw_rich_text`, `draw_line_of_text`**: with the `Canvas` to draw on. `draw_player` takes none yet, since it draws nothing.

## Tunables

| Key | Where | What it controls | Unit |
| --- | --- | --- | --- |
| `border_size`, `padding` | `game/assets/<namespace>/window/<id>/data.json` | A window's border, and the space inside a tooltip | canvas pixels |
| `TILE_SIZE`, `FONT_SIZE`, `LINE_HEIGHT`, `PROMPT_FONT_SIZE` | `game/crates/data/src/consts.rs` | A block, rich text, the step between its lines, and prompts | canvas pixels |

## Edge cases

- **`soulrend:basic`** has no `padding`, so its JSON doesn't parse and it falls back to its textures' size.
- **A missing corner, side or center** panics, naming all three.
- **A PNG that doesn't decode** stops the game at start, naming its key.
- **A font that is missing or doesn't decode** stops the game at start, naming its file.

## Deferred

None.

## Rationale

None.

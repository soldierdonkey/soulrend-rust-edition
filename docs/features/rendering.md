# rendering

Textures, the font, and drawing scenes, creatures, windows and text. Behaviour is in the spec: [rendering](../spec/rendering.md).

## Files

- `game/crates/render/src/sprites.rs`: textures from the PNGs, baked modular sprites
- `game/crates/render/src/sprites/tests.rs`: its tests
- `game/crates/render/src/scene.rs`: `draw_scene`: the tiles in view. `view_corner` and `to_canvas` turn a place on the map into a canvas pixel
- `game/crates/render/src/creature.rs`: `draw_creature`: a creature's body and the weapon in its hand, from `Creature::parts` ([kinematics](kinematics.md#how-it-works))
- `game/crates/render/src/creature/tests.rs`: its tests
- `game/crates/render/src/threepatch.rs`: `draw_3_patch_window`
- `game/crates/render/src/threepatch/tests.rs`: its tests
- `game/crates/render/src/rich_text.rs`: `draw_rich_text`
- `game/crates/render/src/rich_text/tests.rs`: its tests
- `game/crates/render/src/text.rs`: `draw_line_of_text` and `measure_line_of_text`
- `game/crates/render/src/font.rs`: `Font`, the game's one font, and `measure_text`
- `game/crates/render/src/font/tests.rs`: its tests
- `game/crates/render/src/letters.rs`: `Letters`, the textures that hold each letter once per size
- `game/crates/render/src/letters/tests.rs`: its tests
- `game/crates/render/src/gpu.rs`: `Gpu`, the wgpu device and queue, reading a texture back, and `GpuError`
- `game/crates/render/src/gpu/tests.rs`: its tests
- `game/crates/render/src/window_surface.rs`: `WindowSurface`, the part of a window that is drawn on
- `game/crates/render/src/window_surface/tests.rs`: a test of its format
- `game/crates/render/src/canvas.rs`: `Canvas`, the 2D layer, and `SpriteParams`
- `game/crates/render/src/canvas.wgsl`: its shader
- `game/crates/render/src/canvas/tests.rs`: its tests
- `game/crates/render/src/painter.rs`: `Painter`, made once, and `Sprite`, a texture that a `Canvas` can draw
- `game/crates/render/src/pixels.rs`: `Pixels`, an RGBA image in memory, and turning a PNG into one and back
- `game/crates/render/src/pixels/tests.rs`: its tests
- `game/crates/render/src/color.rs`: `Color`, its constants, and its bytes
- `game/crates/render/src/color/tests.rs`: its tests
- `game/crates/render/src/hex_to_color.rs`: a hex number into a `Color`
- `game/crates/data/src/palette.rs`: `Palette`, `HexColor` and `ModularSprite`
- `game/assets/soulrend/palettes/`, `game/assets/soulrend/window/`, `game/assets/config/`, `game/assets/entity/`: palettes, window skins, the font, an unused player sprite

## How it works

`sprites::init` decodes every PNG into `Pixels`, bakes the modular sprites from those, and then makes all the textures, up front. Decoding and baking need no window or graphics device. Drawing functions take the `Canvas` they draw on, and look textures up by key each frame.

A `Painter` is made once from a `Gpu`. It turns `Pixels` into `Sprite`s, and makes empty textures to draw onto (`target`). A `Canvas` draws one picture onto one texture: its calls add to a list, and `finish` sends them. `Gpu::read` copies a finished `target` back into `Pixels`. Quads next to each other with the same texture are one draw call. Rectangles and lines all use one white pixel, so they join each other.

`Canvas::text` draws letters from the `Painter`'s `Letters`, which makes each letter the first time it is needed at a size. A new letter is written to the texture straight away, which is in time for the `Canvas` that needs it. Letters are never moved: when a texture is full, the next letter starts another. `font::get` is the font itself, for measuring; it needs no graphics device.

`Gpu::with_surface` also makes a `WindowSurface`. Each frame, its `show` gives a `Canvas` on the window and then shows what was drawn. It handles a new size, a surface that has to be made again, and a hidden window, so `game` never names a wgpu type.

## Config / tunables

The values are in the file, and only there ([data](data.md#how-it-works)).

| Key | File | Effect |
| --- | --- | --- |
| `text.size` | `game/assets/config/params.ron` | Rich text and the debug overlay's numbers |
| `text.line_height` | `game/assets/config/params.ron` | From one of their lines to the next |
| `text.rule_width`, `text.inline_rule_width` | `game/assets/config/params.ron` | A rule on a line of its own, and one after other text |
| `text.rule_thickness` | `game/assets/config/params.ron` | A rule |
| `text.line_thickness` | `game/assets/config/params.ron` | Underlines and strikethroughs |
| `text.underline_offset` | `game/assets/config/params.ron` | From the baseline down to an underline |

`prompts` is in [menus](menus.md#config--tunables), `tooltip` in [items](items.md#config--tunables), and `TILE_SIZE` in [data](data.md#config--tunables).

## Tests

- `color/tests.rs`: a `Color`'s bytes, and `hex_to_color`.
- `gpu/tests.rs`: `Gpu` opens with no window, and having no adapter, or a window that can't be drawn to, is an error. Opening with a real window isn't tested, and neither is showing a picture in one. The tests have run only on Metal.
- `canvas/tests.rs`: what is sent (a turn, a line's corners, which calls share a draw call, a window's format), and the exact pixels that come back, with no window: sprites, quarter turns, a mirrored sprite, part of a sprite, the thickness of level and upright lines, positions between pixels, order, transparency, colours, and one canvas drawn onto another. They also cover `Gpu::read`, and text: exact pixels, half-transparent text, that what is drawn is inside what `measure_text` gives, and letters that need a new texture in the middle of a picture.
- `window_surface/tests.rs`: an sRGB format is never chosen, and without vsync neither is a present mode that waits for the display.
- `font/tests.rs`: measurements, worked out by hand from the font's grid of squares; that letters have hard edges at the sizes in use; and the panics for a missing or broken font. They need no graphics driver. That `sprites::init` reads the font at start isn't tested. A change to the font's letters changes them.
- `letters/tests.rs`: letters never touch each other or the edge of their texture.
- `threepatch/tests.rs`: a window reaches the edges of its rectangle and no further, and its border is the same on every side.
- `rich_text/tests.rs`: the place and colour of text, and the place and thickness of lines and rules. A tooltip drawn between two pixels is the same, pixel by pixel, as at the nearest whole one. Each `text` value changes a picture. Wrapping and centring aren't tested. They use `soulrend:crimson`'s colours, and the tooltip its window.
- `creature/tests.rs`: a creature's body, the player's. What each test checks, and what none of them can catch, is in [kinematics](kinematics.md#tests).
- `pixels/tests.rs`: each PNG colour type becomes RGBA, and a broken file is an error. An image encoded as a PNG comes back the same, and the PNG names no colour profile. Interlaced files aren't tested.
- `sprites/tests.rs`: a baked sprite's exact pixels, each layer in its own palette, and its panics. Baked sprites are added to the PNGs, and replace one with the same key. Every PNG in `game/assets/` is loaded under its key, and draws its own pixels with `Canvas`. No asset has a modular sprite, so the tests make their own; that `load` passes on the ones in the registry isn't tested. The baking tests use `soulrend:crimson`, so a change to its thresholds changes them.
- The scene, the menus and the prompts are drawn by [main-loop](main-loop.md#tests)'s `frame/tests.rs`. So are the inventory screen and the axe's tooltip. The magenta square for a missing sprite isn't tested.

## Changes

- 2026-12-27: `draw_part` mirrors the sprite of a part that looks left ([kinematics](kinematics.md#changes)).
- 2026-12-26: a tile is 32 canvas pixels, where it was 128, and the view 60 x 33.75 blocks. It was done in two moves. First every length in blocks doubled and a tile became 64 pixels: pictures of the player standing, walking, ducking and in five ticks of the axe's swing were the same as before, pixel by pixel, but for the ground. Then a tile became 32. A script of a jump and four of a fight end as before in each tick, with every length twice what it was. Not measured yet: [the frame time](../spec/debug-tools.md#the-target) with 15 times as many tiles in view.
- 2026-12-25: `draw_player` is `draw_creature`, in `creature.rs`: it draws any `Creature`, and there will be others than the player ([combat](combat.md)). No pixel changed.
- 2026-12-25: added `SpriteParams::flip_x`, and `draw_player` draws the weapon in a creature's hand ([items](items.md#changes)). Nothing else is drawn differently.
- 2026-12-25: `draw_player` draws the parts that `Creature::parts` gives ([kinematics](kinematics.md#changes)). No pixel changed.
- 2026-12-24: a build with `--cfg no_graphics`, for CI, opens no graphics device ([agent-commands](agent-commands.md#how-it-works)). Nothing is drawn differently.
- 2026-12-24: the sizes of rich text and of its rules and lines are in [the params file](../spec/data.md#the-params-file). `draw_rich_text` takes them as `TextParams`, and its corner as a `Vec2`. No pixel changed.
- 2026-12-23: `Gpu::with_surface` takes `vsync`, for `--no-vsync` ([debug-tools](debug-tools.md#the-frame-log)). With it on, the window is shown as before. Without it, only the choice of the mode is tested: no window was opened.
- 2026-12-23: `WindowSurface::show` returns how long it waited for the display, for the frame log ([debug-tools](debug-tools.md#the-frame-log)). Nothing is drawn differently.
- 2026-12-23: added `overlay.rs`, which is [debug-tools](debug-tools.md)'s. Nothing else is drawn differently.
- 2026-12-23: added `Pixels::to_png`, for [headless-render](headless-render.md).
- 2026-12-23: `draw_player` takes a `Creature` in place of the `Player`. No pixel changed.
- 2026-12-23: the window skin `soulrend:basic` has a `padding`, so it parses, and its border is 20 like the others'. Nothing uses it yet. Its file is RON now.
- 2026-12-23: `draw_player` draws the player's body, in the same view as `draw_scene` ([kinematics](kinematics.md#changes)).
- 2026-12-23: `view_corner` and `to_canvas` are split out of `draw_scene`, so that other drawing can share its view. No pixel changed.
- 2026-12-23: the move from macroquad to wgpu and winit (`rendering-wgpu`) is finished. The owner checked it in the running game, fullscreen on macOS: menus, clicks, walking, resizing, and leaving and returning to the window.
- 2026-12-23: `draw_rich_text` rounds the corner it is given to the nearest whole pixel. At half a pixel, rows and columns of its letters were uneven.
- 2026-12-23: the game draws with `Canvas`, in place of macroquad, and `WindowSurface` shows the result. Every drawing function takes the `Canvas`. `sprites::init` takes the `Painter`, and `sprites::font` is gone. In a scratch copy, the menus, the instance screens and play had no pixel different from before.
- 2026-12-23: `Canvas::text` draws text, with the new dependency `fontdue`. The game measures text with it now, with the same results; macroquad still draws it. A missing or broken font stops the game at start; before, plain text fell back to macroquad's built-in font.
- 2026-12-23: wgpu can also use DirectX 12, for Windows machines with no Vulkan driver. The game still draws with macroquad.
- 2026-12-23: PNGs are decoded with the new dependency `png`, and modular sprites are baked from the decoded images, not from textures read back. The game uses both now; the textures are still macroquad's. A broken PNG's panic names its key, and baked sprites are no longer smoothed.
- 2026-12-23: `Gpu::read` reads a texture back into `Pixels`, and tests check what `Canvas` draws with no window.
- 2026-12-23: `Canvas` draws sprites, rectangles and lines with wgpu. The game still draws with macroquad.
- 2026-12-22: `Gpu` opens a wgpu device, with or without a window. The game still draws with macroquad.
- 2026-12-22: `Color` and its constants are our own, `Rect` is `sim`'s, and `Vec2` comes from `glam`, in place of macroquad's. Colours are converted at each macroquad call. Values are unchanged.
- 2026-12-22: the font is now Soulrend MC (regular), replacing monogram, and all text uses it; buttons and prompts used macroquad's built-in font. It is about twice the size of monogram at the same font size, so `FONT_SIZE` halved and `LINE_HEIGHT` was split from it.
- 2026-12-22: moved into the workspace from the single crate, with behaviour unchanged. Baking reads the textures just made; before, it read the sprite registry before it was filled, so any modular sprite would have panicked. No asset uses one yet.

## Gotchas

- The `gpu`, `canvas`, `threepatch`, `rich_text` and `creature` tests, and `every_sprite_draws_its_own_pixels`, need a GPU or a software graphics driver, and fail without one. CI leaves out the marked ones ([agent-commands](agent-commands.md#how-it-works)).
- DirectX 12 has never been run, only type-checked for Windows from macOS. On a Windows machine with a Vulkan driver, the tests use Vulkan.
- A `Color` becomes bytes by dropping the fraction, not rounding ([rendering](../spec/rendering.md#model)).
- Keep font sizes multiples of 8 ([rendering](../spec/rendering.md#the-font)).
- Centred lines start at a whole pixel because `text.size` is a multiple of 16, which makes every line's width even. At 24 or 40, `draw_rich_text` would have to round their offset too.
- `Sprite`s can only be drawn by the `Painter` that made them, so tests in `render` that look sprites up by key share `graphics` in `threepatch/tests.rs`.

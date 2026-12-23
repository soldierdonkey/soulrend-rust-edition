//! Everything under `assets/`, embedded at compile time and parsed into typed
//! registries keyed `namespace:path`.

use std::collections::HashMap;
use std::path::Path;

use include_dir::{Dir, include_dir};
use ron::extensions::Extensions;
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::items::ItemRegistryData;
use crate::kinematics::*;
use crate::palette::{HexColor, ModularSprite, ModularSpriteLayer, Palette};
use crate::tiles::TileRegistryData;
use crate::ui::{ThreePatchRegistryData, UiScreenRegistryData};

mod registry;
pub use self::registry::Registry;

// Embed the unified assets directory at compile time
static ASSET_DIR: Dir = include_dir!("$CARGO_MANIFEST_DIR/../../assets");

/// A data file that didn't parse as the type its folder asks for.
#[derive(Debug, Clone)]
pub struct AssetError {
    pub key: String,
    /// Under `assets/`. Files of different types can share a key.
    pub path: String,
    pub message: String,
}

impl std::fmt::Display for AssetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Error parsing [{}] ({}): {}",
            self.key, self.path, self.message
        )
    }
}

/// The text formats a data file can be in, by extension. JSON goes once every
/// file is RON (docs/spec/data.md#from-json-to-ron).
#[derive(Debug, Clone, Copy, PartialEq)]
enum DataFormat {
    Json,
    Ron,
}

impl DataFormat {
    fn from_extension(extension: &str) -> Option<Self> {
        match extension {
            "json" => Some(Self::Json),
            "ron" => Some(Self::Ron),
            _ => None,
        }
    }

    fn parse<T: DeserializeOwned>(self, bytes: &[u8]) -> Result<T, String> {
        match self {
            Self::Json => serde_json::from_slice(bytes).map_err(|e| e.to_string()),
            // `implicit_some`: an optional field is written as its plain value.
            Self::Ron => ron::Options::default()
                .with_default_extension(Extensions::IMPLICIT_SOME)
                .from_bytes(bytes)
                .map_err(|e| e.to_string()),
        }
    }
}

/// The type folder and the registry key of `<namespace>/<type>/<path>`, or
/// `None` for a file that isn't that deep. A file named `main` or `data` takes
/// its folder's key.
fn registry_key(path: &Path) -> Option<(String, String)> {
    let parts: Vec<String> = path
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    let [namespace, asset_type, folders @ .., _] = parts.as_slice() else {
        return None;
    };
    let stem = path.file_stem()?.to_str()?;
    let mut id: Vec<&str> = folders.iter().map(String::as_str).collect();
    if stem != "main" && stem != "data" {
        id.push(stem);
    }
    Some((asset_type.clone(), format!("{namespace}:{}", id.join("/"))))
}

/// Every embedded file with this extension, with its registry key. `render`
/// makes its textures from these.
pub fn files_with_extension(extension: &str) -> Vec<(String, &'static [u8])> {
    fn walk(dir: &'static Dir, extension: &str, found: &mut Vec<(String, &'static [u8])>) {
        for file in dir.files() {
            if file.path().extension().is_some_and(|e| e == extension)
                && let Some((_, key)) = registry_key(file.path())
            {
                found.push((key, file.contents()));
            }
        }
        for subdir in dir.dirs() {
            walk(subdir, extension, found);
        }
    }
    let mut found = Vec::new();
    walk(&ASSET_DIR, extension, &mut found);
    found
}

/// One embedded file by its path under `assets/`.
pub fn file(path: &str) -> Option<&'static [u8]> {
    ASSET_DIR.get_file(path).map(|file| file.contents())
}

#[derive(Debug, Deserialize, Clone)]
pub struct SoundRegistryData {
    pub volume: f32,
    pub pitch_variance: f32,
}

#[derive(Debug, Deserialize, Clone)]
pub struct MovesetRegistryData {
    pub animation_speed: f32,
    pub combo_chains: Vec<String>,
}

// =========================================================================
// 2. UNIFIED REGISTRY ENGINE MACRO
// =========================================================================
macro_rules! declare_registries {
    (
        custom_assets: {
            $(
                $asset_name:ident : $asset_type:ty => {
                    static: $asset_static:ident,
                    mod: $asset_mod:ident,
                    label: $asset_label:literal,
                    extensions: [$($ext:literal),+],
                    dump: $asset_dump_method:ident ($asset_dump_name:literal),
                    parse: |$bytes_ident:ident, $path_ident:ident| $parse_expr:expr
                }
            ),* $(,)?
        },
        data_files: {
            $(
                $data_name:ident : $data_type:ty => {
                    static: $data_static:ident,
                    mod: $data_mod:ident,
                    label: $data_label:literal,
                    folders: [$($folder:literal),+],
                    dump: $data_dump_method:ident ($data_dump_name:literal),
                }
            ),* $(,)?
        }
    ) => {
        // Generate global underlying static records
        $( static $asset_static: Registry<$asset_type> = Registry::new(); )*
        $( static $data_static: Registry<$data_type> = Registry::new(); )*

        // Generate public APIs dynamically (e.g. sprites::get)
        $(
            pub mod $asset_mod {
                use super::*;
                pub fn get(key: &str) -> Option<&$asset_type> {
                    $asset_static.get(key)
                }
                pub fn find_similar(key: &str) -> Vec<String> { $asset_static.find_similar(key, 3) }
            }
        )*
        $(
            pub mod $data_mod {
                use super::*;
                pub fn get(key: &str) -> Option<&$data_type> {
                    $data_static.get(key)
                }
                pub fn find_similar(key: &str) -> Vec<String> { $data_static.find_similar(key, 3) }
                pub fn iter() -> impl Iterator<Item = (&'static String, &'static $data_type)> { $data_static.iter() }
            }
        )*

        // An internal context structure to pass maps cleanly down the recursive loop
        struct RegistryContext {
            $( $asset_name: HashMap<String, $asset_type>, )*
            $( $data_name: HashMap<String, $data_type>, )*
        }

        /// Parse every embedded file into its registry. Returns the files that
        /// didn't parse; their keys are missing from the registries.
        pub fn init() -> Vec<AssetError> {
            let mut errors = Vec::new();
            let mut ctx = RegistryContext {
                $( $asset_name: HashMap::new(), )*
                $( $data_name: HashMap::new(), )*
            };

            load_dir_recursive(&ASSET_DIR, &mut ctx, &mut errors);

            // =============================================
            // THIS PART IS HARDCODED, LOADS MODULAR SPRITES
            // =============================================

            // Integrated colors in palettes

            for (palette_id, palette_data) in &mut ctx.palette {
                for (_color_id, color_data) in palette_data.colors.iter_mut() {
                    let new = color_data.replace("self", palette_id);
                    *color_data = new;
                }
                if let Some(integrated_hexcolors) = palette_data.integrated_colors.take() {
                    for (hexcolor_id, hexcolor_data) in &integrated_hexcolors {
                        ctx.hexcolor.insert(
                            //namespace:id/color
                            format!{"{}/{}", palette_id, hexcolor_id},
                            HexColor { hex: *hexcolor_data }
                        );
                    }
                }
            }

            // Integrated sprites in items

            for (item_id, item_data) in &mut ctx.items {
                if let Some(integrated_sprite) = item_data.integrated_sprite.take() {
                    ctx.modularsprite.insert(
                        item_id.clone(),
                        integrated_sprite
                    );
                }
            }

            // =============================================
            //              END OF HARDCODING
            // =============================================

            $( $asset_static.init(ctx.$asset_name); )*
            $( $data_static.init(ctx.$data_name); )*
            errors
        }

        fn load_dir_recursive(dir: &Dir, ctx: &mut RegistryContext, errors: &mut Vec<AssetError>) {
            for file in dir.files() {
                let path = file.path();
                if let Some((asset_type, registry_key)) = registry_key(path) {
                    let extension = path.extension().and_then(|s| s.to_str()).unwrap_or("");
                    let bytes = file.contents();

                    // Media Asset Routing Engine
                    $(
                        if $( extension == $ext )||* {
                            let parse_closure = |$bytes_ident: &[u8], $path_ident: &std::path::Path| -> Option<$asset_type> {
                                $parse_expr
                            };
                            if let Some(parsed_val) = parse_closure(bytes, path) {
                                ctx.$asset_name.insert(registry_key, parsed_val);
                            }
                            continue;
                        }
                    )*

                    let Some(format) = DataFormat::from_extension(extension) else { continue; };

                    // Structured Data Deserialization Engine
                    match asset_type.as_str() {
                        $(
                            $( $folder )|* => {
                                match format.parse::<$data_type>(bytes) {
                                    Ok(data) => { ctx.$data_name.insert(registry_key, data); }
                                    Err(e) => errors.push(AssetError {
                                        key: registry_key,
                                        path: path.display().to_string(),
                                        message: e,
                                    }),
                                }
                            }
                        )*
                        _ => {}
                    }
                }
            }

            for subdir in dir.dirs() {
                load_dir_recursive(subdir, ctx, errors);
            }
        }

        pub fn dump_all_diagnostics() {
            println!("\n🚀 --- INITIATING ALL REGISTRY DIAGNOSTIC SYSTEM DUMPS --- 🚀\n");
            $( $asset_static.$asset_dump_method($asset_dump_name); )*
            $( $data_static.$data_dump_method($data_dump_name); )*
        }

        pub fn print_all() {
            println!("--- Unified Database Counters ---");
            $( println!("  {:<24} {}", format!("{}:", $asset_label), $asset_static.len()); )*
            $( println!("  {:<24} {}", format!("{}:", $data_label), $data_static.len()); )*
        }
    };
}

// =========================================================================
// 3. DECLARE THE REGISTRIES (Declarative Configuration)
// =========================================================================
declare_registries! {
    custom_assets: {
        sounds: Vec<u8> => {
            static: SOUND_REGISTRY,
            mod: sounds,
            label: "Sounds",
            extensions: ["wav", "ogg"],
            dump: dump_keys("SOUND AUDIO"),
            parse: |bytes, _path| Some(bytes.to_vec())
        },
        langs: String => {
            static: LANG_REGISTRY,
            mod: langs,
            label: "Languages",
            extensions: ["lang"],
            dump: dump_keys("LANGUAGE FILES"),
            parse: |bytes, _path| String::from_utf8(bytes.to_vec()).ok()
        },
    },

    data_files: {
        tiles: TileRegistryData => {
            static: TILE_DATA_REGISTRY,
            mod: tiles,
            label: "Tiles",
            folders: ["tile", "tiles"],
            dump: dump_detailed("TILE BLUEPRINTS"),
        },
        sound_data: SoundRegistryData => {
            static: SOUND_DATA_REGISTRY,
            mod: sound_data,
            label: "Sound Data",
            folders: ["sound", "sounds"],
            dump: dump_detailed("SOUND DATA"),
        },
        items: ItemRegistryData => {
            static: ITEM_DATA_REGISTRY,
            mod: items,
            label: "Items",
            folders: ["item", "items"],
            dump: dump_detailed("ITEM DATABASE"),
        },
        movesets: MovesetRegistryData => {
            static: MOVESET_DATA_REGISTRY,
            mod: movesets,
            label: "Movesets",
            folders: ["moveset", "movesets"],
            dump: dump_detailed("MOVESET DATABASE"),
        },
        uiscreen: UiScreenRegistryData => {
            static: GUI_DATA_REGISTRY,
            mod: uiscreen,
            label: "UiScreens",
            folders: ["ui", "gui", "uiscreen", "guiscreen"],
            dump: dump_detailed("UI SCREENS"),
        },
        threepatch: ThreePatchRegistryData => {
            static: THREE_PATCH_REGISTRY,
            mod: threepatch,
            label: "ThreePatches",
            folders: ["threepatch", "three_patch", "threepatches", "three_patches", "window", "windows"],
            dump: dump_detailed("THREE PATCH WINDOWS"),
        },
        hexcolor: HexColor => {
            static: HEX_COLOR_REGISTRY,
            mod: hexcolor,
            label: "HexColors",
            folders: ["color", "colors", "hexcolor", "hexcolors", "hex"],
            dump: dump_detailed("HEX COLOR DATABASE"),
        },
        palette: Palette => {
            static: PALETTE_REGISTRY,
            mod: palette,
            label: "Palettes",
            folders: ["palette", "palettes"],
            dump: dump_detailed("PALETTE DATABASE"),
        },
        modularspritelayer: ModularSpriteLayer => {
            static: MODULAR_SPRITE_LAYER_REGISTRY,
            mod: modularspritelayer,
            label: "Modular Sprite Layers",
            folders: ["modular_sprite_layer", "modular_sprite_layers", "sprite_layer", "sprite_layers"],
            dump: dump_detailed("MODULAR SPRITE LAYER DATABASE"),
        },
        modularsprite: ModularSprite => {
            static: MODULAR_SPRITE_REGISTRY,
            mod: modularsprite,
            label: "Modular Sprites",
            folders: ["modular_sprite", "modular_sprites", "mod_sprites", "mod_sprite"],
            dump: dump_detailed("MODULAR SPRITE DATABASE"),
        },
        kinematics: KinematicsRegistryData => {
            static: KINEMATICS_REGISTRY,
            mod: kinematics,
            label: "Inverse Kinematics",
            folders: ["kinematic", "kinematics", "inverse_kinematic", "inverse_kinematics", "kenimatic", "kenimatics", "ragdoll"],
            dump: dump_detailed("INVERSE KINEMATICS DATABASE"),
        },
        torso: TorsoRegistryData => {
            static: TORSO_REGISTRY,
            mod: torso,
            label: "Torsos",
            folders: ["torso", "torsos", "body", "bodies", "chest", "chests"],
            dump: dump_detailed("TORSO DATABASE"),
        },
        head: HeadRegistryData => {
            static: HEAD_REGISTRY,
            mod: head,
            label: "Heads",
            folders: ["head", "heads"],
            dump: dump_detailed("HEAD DATABASE"),
        },
        legset: LegSetRegistryData => {
            static: LEG_SET_REGISTRY,
            mod: legset,
            label: "Leg Sets",
            folders: ["legs", "leg", "leg_set", "legset", "leg_sets", "legsets", "walking_implements"],
            dump: dump_detailed("LEG SET DATABASE"),
        },
        armpair: ArmPairRegistryData => {
            static: ARM_PAIR_REGISTRY,
            mod: armpair,
            label: "Arm Pairs",
            folders: ["arms", "arm", "arm_pair", "armpair", "arm_pairs", "armpairs"],
            dump: dump_detailed("ARM PAIR DATABASE"),
        },
        limb: LimbRegistryData => {
            static: LIMB_REGISTRY,
            mod: limb,
            label: "Limbs",
            folders: ["limb", "limbs", "appendage", "appendages"],
            dump: dump_detailed("LIMB DATABASE"),
        },
        segment: SegmentRegistryData => {
            static: SEGMENT_REGISTRY,
            mod: segment,
            label: "Segments",
            folders: ["segment", "segments", "bone", "bones"],
            dump: dump_detailed("SEGMENT DATABASE"),
        },
        joint: JointRegistryData => {
            static: JOINT_REGISTRY,
            mod: joint,
            label: "Joints",
            folders: ["joint", "joints"],
            dump: dump_detailed("JOINT DATABASE"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Files known not to parse, each with an open todo
    /// (docs/todo/data-asset-check.md). Take a key out when its file is fixed;
    /// never add one to get a change through.
    const KNOWN_BROKEN: [&str; 2] = ["soulrend:basic", "test:iron_axe"];

    #[test]
    fn embedded_assets_parse() {
        let mut errors = init();
        errors.sort_by(|a, b| a.key.cmp(&b.key));
        let keys: Vec<&str> = errors.iter().map(|e| e.key.as_str()).collect();
        assert_eq!(keys, KNOWN_BROKEN, "{errors:#?}");

        // `self` in a palette is its own key, and its colours are registered.
        let crimson = palette::get("soulrend:crimson").unwrap();
        assert_eq!(crimson.colors["main"], "soulrend:crimson/main");
        assert_eq!(crimson.get_color("main").hex, 0xFF0000);
        assert_eq!(crimson.brightness_to_level(0.55), "main");
    }

    #[test]
    fn json_and_ron_parse_to_the_same_value() {
        #[derive(Debug, Deserialize, PartialEq)]
        struct Part {
            size: (f32, f32),
            sprite: String,
            head: Option<String>,
            weapon: Option<String>,
        }
        let json = br#"{"size": [0.5, 1], "sprite": "a:b", "head": "a:c"}"#;
        let ron = br#"(size: (0.5, 1), sprite: "a:b", head: "a:c")"#;
        let expected = Part {
            size: (0.5, 1.0),
            sprite: "a:b".to_string(),
            head: Some("a:c".to_string()),
            weapon: None,
        };
        let parse = |extension: &str, bytes: &[u8]| {
            DataFormat::from_extension(extension)
                .unwrap()
                .parse::<Part>(bytes)
        };
        assert_eq!(parse("json", json).as_ref(), Ok(&expected));
        assert_eq!(parse("ron", ron).as_ref(), Ok(&expected));
        assert!(parse("ron", json).is_err());
        assert_eq!(DataFormat::from_extension("png"), None);
    }

    #[test]
    fn keys_follow_the_path() {
        let key = |path: &str| registry_key(Path::new(path));
        let some = |kind: &str, key: &str| Some((kind.to_string(), key.to_string()));
        assert_eq!(
            key("test/items/iron_axe.json"),
            some("items", "test:iron_axe")
        );
        assert_eq!(
            key("test/tiles/grass/main.png"),
            some("tiles", "test:grass")
        );
        assert_eq!(
            key("soulrend/window/button/hover/side.png"),
            some("window", "soulrend:button/hover/side")
        );
        assert_eq!(key("config/font.ttf"), None);
    }
}

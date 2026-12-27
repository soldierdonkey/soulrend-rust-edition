//! What is wrong with the asset files, for `--check assets` and the tests. It
//! reads the files again rather than the registries, so it needs no `init`.

#[cfg(test)]
mod tests;

use std::collections::{BTreeSet, HashMap};
use std::f32::consts::PI;
use std::fmt;
use std::path::Path;

use crate::assets::{self, DATA_FOLDERS, FONT_PATH, LoadedAssets, SPRITES};
use crate::consts::{HOTBAR_SLOTS, INVENTORY_SLOTS};
use crate::items::{ItemType, WeaponType};
use crate::key::Key;
use crate::levenshtein::closest;
use crate::moves::{KeyPose, Line, MoveKind, MoveRegistryData};
use crate::palette::ModularSpriteLayer;
use crate::params::{PARAMS_PATH, Params};
use crate::poses::{PoseRegistryData, WEAPON_AHEAD};
use crate::tiles::TileType;
use crate::ui::{SlotBinding, UiAction, WidgetKind, WidgetList, WindowType, grid_slot_size};

/// How many keys are suggested for a missing one, as in `global_panic!`.
const SUGGESTIONS: usize = 3;

/// One thing wrong with one asset file.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct AssetProblem {
    /// Under `assets/`.
    pub path: String,
    /// Empty if the file is too few folders deep to have one.
    pub key: String,
    pub message: String,
    /// The keys most like a missing one.
    pub closest: Vec<String>,
}

impl fmt::Display for AssetProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.key.is_empty() {
            write!(f, "{}: {}", self.path, self.message)?;
        } else {
            write!(f, "{} ({}): {}", self.key, self.path, self.message)?;
        }
        if !self.closest.is_empty() {
            write!(f, ". Closest: {}", self.closest.join(", "))?;
        }
        Ok(())
    }
}

/// Every problem in the embedded assets, in order of path.
pub fn check_assets() -> Vec<AssetProblem> {
    let files = assets::embedded_files();
    let mut problems = check(files.iter().copied());
    // Not in `check`, whose tests give it only the files they are about.
    if !files.iter().any(|(path, _)| is_params(path)) {
        let message = "isn't there, and the game can't start without it".to_string();
        problems.push(params_problem(message));
        problems.sort();
    }
    problems
}

fn is_params(path: &Path) -> bool {
    path == Path::new(PARAMS_PATH)
}

fn params_problem(message: String) -> AssetProblem {
    AssetProblem {
        path: PARAMS_PATH.to_string(),
        key: String::new(),
        message,
        closest: Vec::new(),
    }
}

/// The same for any files, given by their paths under `assets/`.
fn check<'a>(files: impl IntoIterator<Item = (&'a Path, &'a [u8])>) -> Vec<AssetProblem> {
    let files: Vec<_> = files.into_iter().collect();
    let loaded = assets::load(files.iter().copied());
    let mut checker = Checker::new(&loaded);
    for (_, bytes) in files.iter().filter(|(path, _)| is_params(path)) {
        if let Err(error) = Params::parse(bytes) {
            let message = format!("doesn't parse: {error}");
            checker.problems.push(params_problem(message));
        }
    }
    checker.unread_files();
    checker.shared_keys();
    checker.parse_errors();
    checker.tiles();
    checker.items();
    checker.palettes();
    checker.modular_sprites();
    checker.screens();
    checker.bodies();
    checker.poses();
    checker.movesets();
    checker.moves();

    let mut problems = checker.problems;
    problems.sort();
    // Slots that share a skin would each report it.
    problems.dedup();
    problems
}

/// The file being checked.
struct CheckedFile<'a> {
    path: String,
    key: &'a str,
}

struct Checker<'a> {
    loaded: &'a LoadedAssets,
    /// The keys of each registry, those of files that don't parse included: such
    /// a file is one problem, and what refers to it isn't another.
    keys: HashMap<&'static str, BTreeSet<&'a str>>,
    problems: Vec<AssetProblem>,
}

impl<'a> Checker<'a> {
    fn new(loaded: &'a LoadedAssets) -> Self {
        let mut keys: HashMap<_, BTreeSet<&str>> = HashMap::new();
        for source in &loaded.sources {
            keys.entry(source.registry)
                .or_default()
                .insert(source.key.as_str());
        }
        Self {
            loaded,
            keys,
            problems: Vec::new(),
        }
    }

    fn from(&self, registry: &str, key: &'a str) -> CheckedFile<'a> {
        CheckedFile {
            path: self.loaded.path_of(registry, key),
            key,
        }
    }

    fn report(&mut self, from: &CheckedFile, message: String, closest: Vec<String>) {
        self.problems.push(AssetProblem {
            path: from.path.clone(),
            key: from.key.to_string(),
            message,
            closest,
        });
    }

    /// Reports `key` unless one of the registries has it. The first of them
    /// names what is missing.
    fn needs(&mut self, from: &CheckedFile, field: &str, registries: &[&str], key: &str) {
        let known = || {
            registries
                .iter()
                .filter_map(|registry| self.keys.get(registry))
                .flatten()
                .copied()
        };
        if known().any(|other| other == key) {
            return;
        }
        let closest = closest(known().collect::<BTreeSet<_>>(), key, SUGGESTIONS);
        let message = format!("`{field}` needs `{key}`, which isn't in {}", registries[0]);
        self.report(from, message, closest);
    }

    /// A texture that is drawn: a PNG, or a modular sprite baked from some.
    fn sprite(&mut self, from: &CheckedFile, field: &str, key: &str) {
        self.needs(from, field, &[SPRITES, "modularsprite"], key);
    }

    /// The textures that `draw_3_patch_window` draws.
    fn three_patch(&mut self, from: &CheckedFile, field: &str, key: &str) {
        for part in ["corner", "side", "center"] {
            self.sprite(from, field, &format!("{key}/{part}"));
        }
    }

    /// Files that the game embeds and never looks at.
    fn unread_files(&mut self) {
        for path in &self.loaded.without_key {
            let name = Path::new(path).file_name().unwrap_or_default();
            // Such as the `.DS_Store` that macOS leaves in a folder.
            let hidden = name.to_string_lossy().starts_with('.');
            let by_path = Path::new(path) == Path::new(FONT_PATH) || is_params(Path::new(path));
            if hidden || by_path {
                continue;
            }
            let file = CheckedFile {
                path: path.clone(),
                key: "",
            };
            let message = "isn't read: it isn't in `<namespace>/<type>/`".to_string();
            self.report(&file, message, Vec::new());
        }
        for unread in &self.loaded.unread {
            let file = CheckedFile {
                path: unread.path.clone(),
                key: &unread.key,
            };
            let folder = &unread.folder;
            let message = format!("isn't read: no registry reads the type folder `{folder}`");
            let folders = closest(DATA_FOLDERS.iter().copied(), folder, SUGGESTIONS);
            self.report(&file, message, folders);
        }
    }

    /// Two files that give one key in one registry: only the last read counts.
    fn shared_keys(&mut self) {
        let mut first_paths: HashMap<(&str, &str), &str> = HashMap::new();
        for source in &self.loaded.sources {
            let id = (source.registry, source.key.as_str());
            let Some(first) = first_paths.get(&id) else {
                first_paths.insert(id, &source.path);
                continue;
            };
            let message = format!(
                "has the same key in {} as {first}, so only one of them is used",
                source.registry
            );
            let file = CheckedFile {
                path: source.path.clone(),
                key: &source.key,
            };
            self.report(&file, message, Vec::new());
        }
    }

    fn parse_errors(&mut self) {
        for error in &self.loaded.errors {
            let from = CheckedFile {
                path: error.path.clone(),
                key: &error.key,
            };
            let message = format!("doesn't parse: {}", error.message);
            self.report(&from, message, Vec::new());
        }
    }

    fn tiles(&mut self) {
        for (key, tile) in &self.loaded.tiles {
            let from = self.from("tiles", key);
            if let TileType::Solid(sprite) = &tile.tile_type {
                self.sprite(&from, "tile_type", sprite);
            }
        }
    }

    fn items(&mut self) {
        for (key, item) in &self.loaded.items {
            let from = self.from("items", key);
            self.sprite(&from, "sprite", &item.sprite);
            self.needs(&from, "palette", &["palette"], &item.palette);
            if let ItemType::Weapon(weapon) = &item.item_type {
                self.sprite(&from, "item_type.sprite", &weapon.sprite);
                self.weapon(&from, weapon);
            }
        }
    }

    /// Its sprite is scaled by `length` over the distance between the points, and
    /// its moves' ticks and damage by `weight_index`.
    fn weapon(&mut self, from: &CheckedFile, weapon: &WeaponType) {
        if let Some(moveset) = &weapon.moveset {
            self.needs(from, "item_type.moveset", &["movesets"], moveset);
        }
        let WeaponType {
            weight_index,
            length,
            grip,
            tip,
            edge: (start, end),
            ..
        } = *weapon;
        for (field, number) in [("length", length), ("weight_index", weight_index)] {
            if number <= 0.0 || !number.is_finite() {
                let message = format!("`item_type.{field}` must be more than 0, not {number}");
                self.report(from, message, Vec::new());
            }
        }
        let apart = (tip.0 - grip.0).hypot(tip.1 - grip.1);
        if apart == 0.0 || !apart.is_finite() {
            let message = "`item_type.grip` and `item_type.tip` must be two points".to_string();
            self.report(from, message, Vec::new());
        }
        // NaN isn't in the range either.
        if !(0.0 <= start && start < end && end <= 1.0) {
            let message =
                "`item_type.edge` must be two fractions from 0 to 1, the smaller first".to_string();
            self.report(from, message, Vec::new());
        }
    }

    fn palettes(&mut self) {
        for (key, palette) in &self.loaded.palette {
            let from = self.from("palette", key);
            for (name, color) in &palette.colors {
                self.needs(&from, &format!("colors.{name}"), &["hexcolor"], color);
            }
            if palette.thresholds.is_empty() {
                self.report(&from, "`thresholds` is empty".to_string(), Vec::new());
            }
            for (_, name) in &palette.thresholds {
                if !palette.colors.contains_key(name) {
                    let message = format!("`thresholds` needs `{name}`, which isn't in `colors`");
                    self.report(&from, message, palette.find_similar(name, SUGGESTIONS));
                }
            }
            if let Some(background) = &palette.background {
                self.needs(&from, "background", &["threepatch"], background);
                self.three_patch(&from, "background", background);
            }
        }
    }

    fn modular_sprites(&mut self) {
        for (key, sprite) in &self.loaded.modularsprite {
            let from = self.from("modularsprite", key);
            if sprite.layers.is_empty() {
                self.report(&from, "`layers` is empty".to_string(), Vec::new());
            }
            for layer in &sprite.layers {
                self.layer(&from, layer);
            }
        }
        for (key, layer) in &self.loaded.modularspritelayer {
            let from = self.from("modularspritelayer", key);
            self.layer(&from, layer);
        }
    }

    /// The base has to be a PNG: a modular sprite isn't baked from another.
    fn layer(&mut self, from: &CheckedFile, layer: &ModularSpriteLayer) {
        self.needs(from, "base", &[SPRITES], &layer.base);
        self.needs(from, "palette", &["palette"], &layer.palette);
    }

    fn screens(&mut self) {
        for (key, screen) in &self.loaded.uiscreen {
            let from = self.from("uiscreen", key);
            self.window(&from, "window", &screen.window);
            self.widgets(&from, &screen.widgets);
            for (pressed, action) in &screen.keys {
                self.action(&from, action);
                if matches!(pressed, Key::Escape | Key::E) {
                    let message = format!(
                        "`keys` can't have {pressed:?}, which the game uses on every screen"
                    );
                    self.report(&from, message, Vec::new());
                }
            }
        }
    }

    fn window(&mut self, from: &CheckedFile, field: &str, window: &WindowType) {
        match window {
            WindowType::Ui(window) => self.three_patch(from, field, &window.sprite),
            WindowType::Background(sprite) => self.sprite(from, field, sprite),
            WindowType::None => {}
        }
    }

    /// Play indexes the inventory with it, so one that isn't there would panic.
    fn slot(&mut self, from: &CheckedFile, field: &str, slot: &SlotBinding) {
        let (name, count) = match slot {
            SlotBinding::Hotbar(_) => ("hotbar", HOTBAR_SLOTS),
            SlotBinding::Inventory(_) => ("inventory", INVENTORY_SLOTS),
            SlotBinding::Armor(_) | SlotBinding::Mouse => return,
        };
        if !slot.exists() {
            let last = count - 1;
            let message = format!("`{field}` has {slot:?}, and the {name}'s slots are 0 to {last}");
            self.report(from, message, Vec::new());
        }
    }

    /// A slot has no pressed look.
    fn slot_skin(&mut self, from: &CheckedFile, sprite: &Option<String>) {
        for look in ["normal", "hover"] {
            if let Some(sprite) = sprite {
                self.three_patch(from, "sprite", &format!("{sprite}/{look}"));
            }
        }
    }

    /// The looks are those that `draw_widgets` in `game` draws.
    fn widgets(&mut self, from: &CheckedFile, widgets: &WidgetList) {
        for widget in &widgets.list {
            match &widget.kind {
                WidgetKind::TextButton { action, slice, .. } => {
                    self.action(from, action);
                    for look in ["normal", "hover", "pressed"] {
                        if let Some(slice) = slice {
                            self.three_patch(from, "slice", &format!("{slice}/{look}"));
                        }
                    }
                }
                WidgetKind::SpriteButton { action, sprite } => {
                    self.action(from, action);
                    for look in ["normal", "hover", "pressed"] {
                        self.sprite(from, "sprite", &format!("{sprite}/{look}"));
                    }
                }
                WidgetKind::InventorySlot {
                    binding, sprite, ..
                } => {
                    self.slot(from, "binding", binding);
                    self.slot_skin(from, sprite);
                }
                WidgetKind::SlotGrid {
                    slots,
                    columns,
                    gap,
                    sprite,
                    picked,
                } => {
                    for slot in slots {
                        self.slot(from, "slots", slot);
                    }
                    self.slot_skin(from, sprite);
                    if let Some(picked) = picked {
                        self.three_patch(from, "picked", picked);
                    }
                    let (w, h) = grid_slot_size(widget.size, slots.len(), *columns, *gap);
                    if slots.is_empty() {
                        self.report(from, "`slots` is empty".to_string(), Vec::new());
                    } else if w <= 0.0 || h <= 0.0 {
                        let message = format!("`size` leaves each slot of a grid {w}x{h}");
                        self.report(from, message, Vec::new());
                    }
                }
                WidgetKind::Label { .. } => {}
                WidgetKind::Group {
                    widgets,
                    background_type,
                } => {
                    self.window(from, "background_type", background_type);
                    self.widgets(from, widgets);
                }
            }
        }
    }

    fn action(&mut self, from: &CheckedFile, action: &UiAction) {
        match action {
            UiAction::OpenMenu(screen) => self.needs(from, "action", &["uiscreen"], screen),
            UiAction::SwitchItemWithMouse(slot) => self.slot(from, "action", slot),
            UiAction::CloseCurrentMenu | UiAction::StartInstance => {}
        }
    }

    /// A body and its parts, each in its own file.
    fn bodies(&mut self) {
        let loaded = self.loaded;
        for (key, body) in &loaded.kinematics {
            let from = self.from("kinematics", key);
            self.needs(&from, "torso", &["torso"], &body.torso);
            if let Some(head) = &body.head {
                self.needs(&from, "head", &["head"], head);
            }
            self.needs(&from, "leg_set", &["legset"], &body.leg_set);
            for arms in &body.arm_pairs {
                self.needs(&from, "arm_pairs", &["armpair"], arms);
            }
            for limb in &body.other_limbs {
                self.needs(&from, "other_limbs", &["limb"], limb);
            }
            for (field, pose) in [
                ("duck", &body.duck),
                ("stumble", &body.stumble),
                ("get_up", &body.get_up),
                ("hang", &body.hang),
                ("climb", &body.climb),
            ] {
                if let Some(pose) = pose {
                    self.needs(&from, field, &["pose"], pose);
                }
            }
        }
        for (key, legs) in &loaded.legset {
            let from = self.from("legset", key);
            for leg in &legs.legs {
                self.needs(&from, "legs", &["limb"], leg);
                let hip = loaded.limb.get(leg).map(|leg| leg.connection_point.1);
                // How high it is says how soon a push dies away
                // (docs/spec/combat.md#push).
                if hip.is_some_and(|hip| hip >= 1.0 || !hip.is_finite()) {
                    let message = format!("`legs` has `{leg}`, whose hip isn't above the ground");
                    self.report(&from, message, Vec::new());
                }
            }
        }
        for (key, pair) in &loaded.armpair {
            let from = self.from("armpair", key);
            for arm in [&pair.arms.0, &pair.arms.1] {
                self.needs(&from, "arms", &["limb"], arm);
            }
        }
        for (key, limb) in &loaded.limb {
            let from = self.from("limb", key);
            self.needs(&from, "upper", &["segment"], &limb.upper);
            self.needs(&from, "lower", &["segment"], &limb.lower);
            self.needs(&from, "connection", &["joint"], &limb.connection);
            self.needs(&from, "bend", &["joint"], &limb.bend);
        }

        let torsos = loaded.torso.iter();
        let torsos = torsos.map(|(k, v)| ("torso", k, &v.sprite, v.weight));
        let heads = loaded.head.iter();
        let heads = heads.map(|(k, v)| ("head", k, &v.sprite, v.weight));
        let segments = loaded.segment.iter();
        let segments = segments.map(|(k, v)| ("segment", k, &v.sprite, v.weight));
        let joints = loaded.joint.iter();
        let joints = joints.map(|(k, v)| ("joint", k, &v.sprite, v.weight));
        for (registry, key, sprite, weight) in torsos.chain(heads).chain(segments).chain(joints) {
            let from = self.from(registry, key);
            self.sprite(&from, "sprite", sprite);
            if weight <= 0.0 || !weight.is_finite() {
                let message = format!("`weight` must be more than 0, not {weight}");
                self.report(&from, message, Vec::new());
            }
        }
    }

    /// RON has `inf` and `NaN`, and either would lose the whole body.
    fn poses(&mut self) {
        for (key, pose) in &self.loaded.pose {
            let from = self.from("pose", key);
            // Every field is named, so that a new one doesn't compile until it
            // is here too.
            let PoseRegistryData {
                hips,
                lean,
                front_hand,
                back_hand,
                weapon,
                front_foot,
                back_foot,
            } = *pose;
            let place = |place: Option<(f32, f32)>| place.unwrap_or_default();
            for (field, numbers) in [
                ("hips", (hips, 0.0)),
                ("lean", (lean, 0.0)),
                ("front_hand", place(front_hand)),
                ("back_hand", place(back_hand)),
                ("weapon", (weapon.unwrap_or_default(), 0.0)),
                ("front_foot", place(front_foot)),
                ("back_foot", place(back_foot)),
            ] {
                if !numbers.0.is_finite() || !numbers.1.is_finite() {
                    let message = format!("`{field}` must be finite numbers");
                    self.report(&from, message, Vec::new());
                }
            }
        }
    }

    fn movesets(&mut self) {
        let loaded = self.loaded;
        for (key, moveset) in &loaded.movesets {
            let from = self.from("movesets", key);
            for (field, moves, strikes) in [
                ("strikes", &moveset.strikes, true),
                ("parries", &moveset.parries, false),
            ] {
                for key in moves {
                    self.needs(&from, field, &["moves"], key);
                    let Some(data) = loaded.moves.get(key) else {
                        continue;
                    };
                    if matches!(data.kind, MoveKind::Strike { .. }) != strikes {
                        let other = if strikes { "a parry" } else { "a strike" };
                        let message = format!("`{field}` has `{key}`, which is {other}");
                        self.report(&from, message, Vec::new());
                    }
                }
            }
            if let Some(stance) = &moveset.stance {
                self.needs(&from, "stance", &["pose"], stance);
            }
        }
    }

    fn moves(&mut self) {
        for (key, data) in &self.loaded.moves {
            let from = self.from("moves", key);
            if data.active == 0 {
                let message = "`active` is 0, so the move never does anything".to_string();
                self.report(&from, message, Vec::new());
            }
            match &data.kind {
                MoveKind::Strike {
                    damage, own_push, ..
                } => self.strike(&from, data, *damage, *own_push),
                MoveKind::Parry { ticks, lines, .. } => self.parry(&from, data, *ticks, lines),
            }
            self.not_below_0(&from, "cost", data.cost);
            self.not_below_0(&from, "push", data.push);
            for (field, (startup, active, recovery)) in [("walk", data.walk), ("reach", data.reach)]
            {
                // NaN isn't in the range either.
                if ![startup, active, recovery]
                    .iter()
                    .all(|part| (0.0..=1.0).contains(part))
                {
                    let message = format!("`{field}` must be fractions from 0 to 1");
                    self.report(&from, message, Vec::new());
                }
            }
            self.key_poses(&from, data);
        }
    }

    fn not_below_0(&mut self, from: &CheckedFile, field: &str, number: f32) {
        if number < 0.0 || !number.is_finite() {
            let message = format!("`{field}` must be 0 or more, not {number}");
            self.report(from, message, Vec::new());
        }
    }

    /// The first tick of a move can still turn the creature, and its weapon with it.
    /// An active one would sweep from the other side of the body.
    fn strike(&mut self, from: &CheckedFile, data: &MoveRegistryData, damage: f32, own_push: f32) {
        self.not_below_0(from, "damage", damage);
        if !own_push.is_finite() {
            let message = format!("`own_push` must be a finite number, not {own_push}");
            self.report(from, message, Vec::new());
        }
        if data.startup == 0 {
            let message = "`startup` is 0, and a strike needs a tick for its weapon to start from"
                .to_string();
            self.report(from, message, Vec::new());
        }
    }

    /// In `startup` nothing is parried yet, and `recovery` is what a parry costs.
    fn parry(
        &mut self,
        from: &CheckedFile,
        data: &MoveRegistryData,
        (first, last): (u32, u32),
        lines: &[Line],
    ) {
        let [startup, active, _] = data.last_ticks();
        // An `active` of 0 is a problem of its own.
        if data.active != 0 && !(startup < first && first <= last && last <= active) {
            let start = startup.saturating_add(1);
            let message = format!(
                "`ticks` must be two ticks of `active`, which is {start} to {active}, the \
                 earlier first, not ({first}, {last})"
            );
            self.report(from, message, Vec::new());
        }
        if lines.is_empty() {
            let message = "`lines` is empty, so it parries nothing".to_string();
            self.report(from, message, Vec::new());
        }
    }

    fn key_poses(&mut self, from: &CheckedFile, data: &MoveRegistryData) {
        if data.poses.is_empty() {
            self.report(from, "`poses` is empty".to_string(), Vec::new());
        }
        let [_, _, end] = data.last_ticks();
        let mut before = 0;
        for key_pose in &data.poses {
            let tick = key_pose.tick;
            self.needs(from, "poses", &["pose"], &key_pose.pose);
            if tick == 0 {
                let message = "`poses` has tick 0, and ticks count from 1".to_string();
                self.report(from, message, Vec::new());
            } else if tick <= before {
                let message = format!(
                    "`poses` has tick {tick} after tick {before}. They go in order, one for each tick"
                );
                self.report(from, message, Vec::new());
            }
            if tick > end {
                let message = format!("`poses` has tick {tick}, and the move ends at tick {end}");
                self.report(from, message, Vec::new());
            }
            before = tick;
        }
        // A blend turns the weapon the short way round. As written, since that is
        // what the author sees.
        for pair in data.poses.windows(2) {
            let angle = |key_pose: &KeyPose| {
                let pose = self.loaded.pose.get(&key_pose.pose)?;
                Some(pose.weapon.unwrap_or(WEAPON_AHEAD))
            };
            let (Some(first), Some(second)) = (angle(&pair[0]), angle(&pair[1])) else {
                continue;
            };
            let turn = (second - first).abs();
            // One that isn't finite is the pose's problem.
            if turn >= PI && turn.is_finite() {
                let message = format!(
                    "`poses` turns the weapon {turn:.2} from `{}` to `{}`. Half a turn or more \
                     goes the other way round",
                    pair[0].pose, pair[1].pose
                );
                self.report(from, message, Vec::new());
            }
        }
    }
}

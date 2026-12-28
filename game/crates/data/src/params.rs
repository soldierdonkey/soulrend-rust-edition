//! The numbers that set how the game plays and how its text is laid out, from
//! one file (docs/spec/data.md#the-params-file). There is no global: `main` in
//! `game` reads them once and they are handed down, so a test can use its own.

#[cfg(test)]
mod tests;

use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::assets::{self, DataFormat};

/// Under `assets/`. It is read by its path, so it has no key.
pub const PARAMS_PATH: &str = "config/params.ron";
/// The file's name in the folder that `--data` gives.
const FILE_NAME: &str = "params.ron";

/// What each number is, and its unit, is beside it in the file.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Params {
    pub movement: MovementParams,
    pub poses: PoseParams,
    pub balance: BalanceParams,
    pub fall: FallParams,
    pub player: PlayerParams,
    pub terrain: TerrainParams,
    pub text: TextParams,
    pub tooltip: TooltipParams,
    pub prompts: PromptParams,
    pub bars: BarParams,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MovementParams {
    pub gravity: f32,
    pub walk_speed: f32,
    pub walk_change: f32,
    pub air_change: f32,
    pub jump_speed: f32,
    pub jump_early: u32,
    pub jump_late: u32,
    pub friction: f32,
    pub skin: f32,
    pub duck_walk: f32,
    pub step_rise: f32,
    pub hang: f32,
    pub grab_reach: f32,
    pub climb: u32,
    pub ledge_jump_speed: f32,
    pub ledge_jump_away: f32,
    pub hold_push: f32,
    pub shake: u32,
    pub shake_lean: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PoseParams {
    pub blend: u32,
    pub turn: u32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BalanceParams {
    pub leave: f32,
    pub wall_speed: f32,
    pub flinch: f32,
    pub step: u32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FallParams {
    pub wait: u32,
    pub get_up: u32,
    pub settle: u32,
    pub friction: f32,
    pub drag: f32,
    pub topple: f32,
    pub crawl_speed: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayerParams {
    pub start: (f32, f32),
    pub attributes: AttributeParams,
    pub stats: StatParams,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttributeParams {
    pub max_hp: f32,
    pub max_mp: f32,
    pub max_stamina: f32,
    pub stamina_regen: f32,
    pub stamina_pause: u32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatParams {
    pub hp: f32,
    pub mp: f32,
    pub stamina: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TerrainParams {
    pub size: (u32, u32),
    pub seed: u32,
    pub octaves: u32,
    pub frequency: f64,
    pub amplitude: f32,
    pub base_height: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextParams {
    pub size: f32,
    pub line_height: f32,
    pub rule_width: f32,
    pub inline_rule_width: f32,
    pub rule_thickness: f32,
    pub line_thickness: f32,
    pub underline_offset: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TooltipParams {
    pub max_width: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PromptParams {
    pub size: f32,
    pub play_x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BarParams {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub gap: f32,
    pub flash: u32,
}

impl Params {
    /// The game's own values.
    pub fn embedded() -> Result<Self, String> {
        assets::file(PARAMS_PATH)
            .ok_or_else(|| "it isn't in the game's assets".to_string())
            .and_then(Self::parse)
            .map_err(|error| cannot_read(PARAMS_PATH, &error))
    }

    /// The values in the folder's `params.ron`, in place of all of the game's
    /// own.
    pub fn from_dir(folder: &Path) -> Result<Self, String> {
        let path = folder.join(FILE_NAME);
        fs::read(&path)
            .map_err(|error| error.to_string())
            .and_then(|bytes| Self::parse(&bytes))
            .map_err(|error| cannot_read(&path.display().to_string(), &error))
    }

    /// Values that stay the same, so that tuning the game breaks no test. Only
    /// tests call it. It isn't `cfg(test)`, which other crates' tests don't set
    /// here.
    pub fn for_tests() -> Self {
        Self::parse(include_bytes!("../test_values/params.ron"))
            .unwrap_or_else(|error| panic!("Params Error: test_values/params.ron: {error}"))
    }

    /// The error says what is wrong with the file, and where.
    pub(crate) fn parse(bytes: &[u8]) -> Result<Self, String> {
        let params: Self = DataFormat::Ron.parse(bytes)?;
        params.check()?;
        Ok(params)
    }

    /// What parsing alone lets through and can't work. Other values are let be,
    /// however odd: trying them is what the file is for.
    fn check(&self) -> Result<(), String> {
        // Every field is named, so that a new one doesn't compile until it is
        // here too.
        let Self {
            movement:
                MovementParams {
                    gravity,
                    walk_speed,
                    walk_change,
                    air_change,
                    jump_speed,
                    // Any number of ticks works.
                    jump_early: _,
                    jump_late: _,
                    friction,
                    skin,
                    duck_walk,
                    step_rise,
                    hang,
                    grab_reach,
                    // Any number of ticks works.
                    climb: _,
                    ledge_jump_speed,
                    ledge_jump_away,
                    hold_push,
                    // The same.
                    shake: _,
                    shake_lean,
                },
            // Any number of ticks works, 0 too.
            poses: PoseParams { blend: _, turn: _ },
            balance:
                BalanceParams {
                    leave,
                    wall_speed,
                    flinch,
                    step: _,
                },
            // The same for these.
            fall:
                FallParams {
                    wait: _,
                    get_up: _,
                    settle: _,
                    friction: fall_friction,
                    drag,
                    topple,
                    crawl_speed,
                },
            player:
                PlayerParams {
                    start: (start_x, start_y),
                    attributes:
                        AttributeParams {
                            max_hp,
                            max_mp,
                            max_stamina,
                            stamina_regen,
                            // Any number of ticks works.
                            stamina_pause: _,
                        },
                    stats: StatParams { hp, mp, stamina },
                },
            terrain:
                TerrainParams {
                    size: (columns, rows),
                    seed: _,
                    octaves,
                    frequency,
                    amplitude,
                    base_height,
                },
            text:
                TextParams {
                    size: text_size,
                    line_height,
                    rule_width,
                    inline_rule_width,
                    rule_thickness,
                    line_thickness,
                    underline_offset,
                },
            tooltip: TooltipParams { max_width },
            prompts:
                PromptParams {
                    size: prompt_size,
                    play_x,
                    y,
                },
            bars:
                BarParams {
                    x: bars_x,
                    y: bars_y,
                    width: bar_width,
                    height: bar_height,
                    gap: bar_gap,
                    // Any number of ticks works.
                    flash: _,
                },
        } = *self;

        // RON has `inf` and `NaN`, and a number too big for its type is `inf`.
        let numbers = [
            ("movement.gravity", gravity),
            ("movement.walk_speed", walk_speed),
            ("movement.walk_change", walk_change),
            ("movement.air_change", air_change),
            ("movement.jump_speed", jump_speed),
            ("movement.friction", friction),
            ("movement.skin", skin),
            ("movement.duck_walk", duck_walk),
            ("movement.step_rise", step_rise),
            ("movement.hang", hang),
            ("movement.grab_reach", grab_reach),
            ("movement.ledge_jump_speed", ledge_jump_speed),
            ("movement.ledge_jump_away", ledge_jump_away),
            ("movement.hold_push", hold_push),
            ("movement.shake_lean", shake_lean),
            ("balance.leave", leave),
            ("balance.wall_speed", wall_speed),
            ("balance.flinch", flinch),
            ("fall.friction", fall_friction),
            ("fall.drag", drag),
            ("fall.topple", topple),
            ("fall.crawl_speed", crawl_speed),
            ("player.start", start_x),
            ("player.start", start_y),
            ("player.attributes.max_hp", max_hp),
            ("player.attributes.max_mp", max_mp),
            ("player.attributes.max_stamina", max_stamina),
            ("player.attributes.stamina_regen", stamina_regen),
            ("player.stats.hp", hp),
            ("player.stats.mp", mp),
            ("player.stats.stamina", stamina),
            ("terrain.frequency", frequency as f32),
            ("terrain.amplitude", amplitude),
            ("terrain.base_height", base_height),
            ("text.size", text_size),
            ("text.line_height", line_height),
            ("text.rule_width", rule_width),
            ("text.inline_rule_width", inline_rule_width),
            ("text.rule_thickness", rule_thickness),
            ("text.line_thickness", line_thickness),
            ("text.underline_offset", underline_offset),
            ("tooltip.max_width", max_width),
            ("prompts.size", prompt_size),
            ("prompts.play_x", play_x),
            ("prompts.y", y),
            ("bars.x", bars_x),
            ("bars.y", bars_y),
            ("bars.width", bar_width),
            ("bars.height", bar_height),
            ("bars.gap", bar_gap),
        ];
        for (field, number) in numbers {
            if !number.is_finite() {
                return Err(format!("`{field}` must be a finite number, not {number}"));
            }
        }

        for (field, number) in [
            ("text.size", text_size),
            ("text.line_height", line_height),
            ("tooltip.max_width", max_width),
            ("prompts.size", prompt_size),
        ] {
            if number <= 0.0 {
                return Err(format!("`{field}` must be more than 0, not {number}"));
            }
        }
        // The likeliest slip, since y grows downward.
        for (field, speed) in [
            ("movement.jump_speed", jump_speed),
            ("movement.ledge_jump_speed", ledge_jump_speed),
        ] {
            if speed >= 0.0 {
                return Err(format!(
                    "`{field}` must be less than 0, which is up, not {speed}"
                ));
            }
        }
        // Less would be into the wall.
        if ledge_jump_away < 0.0 {
            return Err(format!(
                "`movement.ledge_jump_away` must be at least 0, not {ledge_jump_away}"
            ));
        }
        // Inset by more from both sides, a body one block wide would have no
        // box left.
        if !(0.0..0.5).contains(&skin) {
            return Err(format!(
                "`movement.skin` must be from 0 to less than 0.5, not {skin}"
            ));
        }
        // At 0 only a creature at rest would be steady again, and past 1 it would be
        // before it had lost its balance.
        if leave <= 0.0 || leave > 1.0 {
            return Err(format!(
                "`balance.leave` must be more than 0 and at most 1, not {leave}"
            ));
        }
        // More would throw a body back the way it came.
        if !(0.0..=1.0).contains(&drag) {
            return Err(format!("`fall.drag` must be from 0 to 1, not {drag}"));
        }
        if columns == 0 || rows == 0 {
            return Err(format!(
                "`terrain.size` must be more than 0 both ways, not ({columns}, {rows})"
            ));
        }
        // The noise would quietly use the nearest of these.
        if !(1..=32).contains(&octaves) {
            return Err(format!(
                "`terrain.octaves` must be from 1 to 32, not {octaves}"
            ));
        }
        Ok(())
    }
}

fn cannot_read(path: &str, error: &str) -> String {
    format!("Params Error: Could not read '{path}': {error}")
}

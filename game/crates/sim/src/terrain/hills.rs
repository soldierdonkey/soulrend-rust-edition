use data::params::TerrainParams;
use noise::{Fbm, MultiFractal, NoiseFn, OpenSimplex};

use crate::scene::SceneMap;

#[cfg(test)]
mod tests;

/// Hills of grass under air. The same params always give the same map.
pub fn generate_hills(params: &TerrainParams) -> SceneMap {
    let TerrainParams {
        size: (width, height),
        seed,
        octaves,
        frequency,
        amplitude,
        base_height,
    } = *params;
    let noise = Fbm::<OpenSimplex>::new(seed)
        .set_octaves(octaves as usize)
        .set_frequency(frequency);
    let mut output_map = SceneMap::new(width, height);
    for x in 0..width as usize {
        // One line through the noise. The frequency stretches it here as well as
        // in `noise`, so it counts twice.
        let noise_here = noise.get([x as f64 * frequency, 0.0]);
        // The noise is between -1 and 1.
        let ground = base_height + (noise_here as f32 * amplitude);
        for y in 0..height as usize {
            if (y as f32) > ground {
                output_map.tiles[y][x].update("test:grass".to_string());
            }
        }
    }
    // Not stdout: a headless run keeps that for its result.
    eprintln!(
        "Generated hills with parameters: frequency={frequency}, amplitude={amplitude}, base_height={base_height}"
    );
    output_map
}

//! The worlds the chip passes through after it erupts.
//!
//! Each theme is a [`Stage`]: its own world around the centred chip, in its own visual style,
//! with the chip restyled to belong there. The camera and the chip's pose come from the
//! director and carry on across cuts, so each cut reads as the same chip changing skin.
//!
//! To add a theme: write a module here that builds a `Box<dyn Stage>`, and add it to [`all`].

use std::ops::Range;
use std::sync::Arc;

use cpu_rasteriser::prelude::*;
use engine::prelude::*;

use crate::chip::Chip;
use crate::director::{INK, Phase};
use crate::shaders::ViewRef;
use crate::shaders::composite::Grade;
use crate::sound::world::WorldSound;

pub mod arctic_aurora;
pub mod ascii_terminal;
pub mod baroque_gold;
pub mod bio_cell;
pub mod black_hole;
pub mod blueprint;
pub mod bokeh_macro;
pub mod candy_land;
pub mod cave_wall;
pub mod clay_stopmotion;
pub mod crt_vector;
pub mod crystal_geode;
pub mod deep_nebula;
pub mod desert_dunes;
pub mod earth;
pub mod flipbook_bw;
pub mod forest;
pub mod glitch;
pub mod glyph_rain;
pub mod halftone;
pub mod kaleidoscope;
pub mod kit;
pub mod knitted_wool;
pub mod lava_lamp;
pub mod lowpoly_peaks;
pub mod marble_hall;
pub mod moonlit_graveyard;
pub mod night_city;
pub mod night_vision;
pub mod oil_meadow;
pub mod orbital_station;
pub mod overlay;
pub mod papercraft;
pub mod parchment_map;
pub mod pastel_vapour;
pub mod pcb_city;
pub mod pencil;
pub mod reef;
pub mod retro_8bit;
pub mod roman_mosaic;
pub mod savanna_silhouette;
pub mod snow_globe;
pub mod stained_glass;
pub mod steampunk_works;
pub mod sumi_e;
pub mod synthwave_grid;
pub mod thermal;
pub mod tilt_shift_diorama;
pub mod topographic;
pub mod toy_brick;
pub mod tropical_island;
pub mod ukiyo_e;
pub mod volcano_crater;
pub mod voxel_world;
pub mod watercolour;
pub mod wireframe_grid;
pub mod xray;
pub mod zen_garden;

/// The fastest the worlds change, in cuts a second: one a frame at 60 fps.
const FASTEST: f64 = 60.0;

/// What a stage needs to draw one frame.
pub struct Scene<'a> {
    /// The camera, with the frame's state (time, the chip's pose) in `view.frame`.
    pub view: ViewRef,
    pub chip: &'a Chip,
    /// A full-screen quad, for backdrops and screen-space passes (see `shaders::screen`).
    pub quad: &'a Model<ObjVertex>,
    /// Seconds since this stage came on screen.
    pub local_time: f32,
    /// The scene target's size in pixels, for stages that render targets of their own.
    pub extent: Extent,
}

/// Something that fills the screen around the chip: the studio, or a themed world.
pub trait Stage {
    /// Renders whatever the stage needs before the scene pass: shadow maps, reflections,
    /// textures of its own. Nothing by default.
    fn prepare(&mut self, _context: &mut RenderContext<'_>, _scene: &Scene<'_>) {}

    /// Draws the stage's world and the chip into the HDR scene pass. Opaque surfaces write their
    /// view distance to alpha (`shaders::scene_colour`); where nothing is drawn alpha is
    /// `shaders::SKY_DISTANCE`.
    fn draw<'a>(&'a self, pass: &mut RenderPass<'_, 'a>, scene: &Scene<'a>);

    /// Restyles the finished HDR scene, for stages whose look is a screen-space effect: renders
    /// into a target of the stage's own and returns it, keeping view distance in alpha. `None`
    /// (the default) keeps the scene as it is.
    fn stylise(
        &mut self,
        _context: &mut RenderContext<'_>,
        _scene: &Scene<'_>,
        _image: Arc<TextureSampler>,
    ) -> Option<Arc<TextureSampler>> {
        None
    }

    /// The colour of a montage word set over the stage's lower third: the captions' off-white by
    /// default. A stage whose ground is light gives a dark ink from its own palette.
    fn caption_ink(&self) -> Vec3 {
        Vec3::new(INK, INK, INK)
    }

    /// The stage's part in the soundtrack: by default the tune on short strings, with nothing of
    /// its own.
    fn sound(&self) -> WorldSound {
        WorldSound::default()
    }

    /// How the finished image is graded.
    fn grade(&self) -> Grade {
        Grade::default()
    }
}

/// A themed world and its name.
pub struct Theme {
    /// A short kebab-case name, for logs and the `--theme` option.
    pub name: &'static str,
    pub stage: Box<dyn Stage>,
}

/// Every theme, in running order.
pub fn all() -> Result<Vec<Theme>, Box<dyn std::error::Error>> {
    Ok(vec![
        Theme {
            name: "reef",
            stage: Box::new(reef::Reef::new()),
        },
        Theme {
            name: "tropical-island",
            stage: Box::new(tropical_island::TropicalIsland::new()),
        },
        Theme {
            name: "earth",
            stage: Box::new(earth::Earth::new()),
        },
        Theme {
            name: "volcano-crater",
            stage: Box::new(volcano_crater::VolcanoCrater::new()),
        },
        Theme {
            name: "voxel-world",
            stage: Box::new(voxel_world::VoxelWorld::new()),
        },
        Theme {
            name: "night-city",
            stage: Box::new(night_city::NightCity::new()),
        },
        Theme {
            name: "forest",
            stage: Box::new(forest::Forest::new()?),
        },
        Theme {
            name: "synthwave-grid",
            stage: Box::new(synthwave_grid::SynthwaveGrid::new()),
        },
        Theme {
            name: "toy-brick",
            stage: Box::new(toy_brick::ToyBrick::new()),
        },
        Theme {
            name: "stained-glass",
            stage: Box::new(stained_glass::StainedGlass::new()),
        },
        Theme {
            name: "steampunk-works",
            stage: Box::new(steampunk_works::SteampunkWorks::new()),
        },
        Theme {
            name: "black-hole",
            stage: Box::new(black_hole::BlackHole::new()),
        },
        Theme {
            name: "parchment-map",
            stage: Box::new(parchment_map::ParchmentMap::new()),
        },
        Theme {
            name: "snow-globe",
            stage: Box::new(snow_globe::SnowGlobe::new()),
        },
        Theme {
            name: "crt-vector",
            stage: Box::new(crt_vector::CrtVector::new()),
        },
        Theme {
            name: "blueprint",
            stage: Box::new(blueprint::Blueprint::new()),
        },
        Theme {
            name: "halftone",
            stage: Box::new(halftone::ComicHalftone::new()),
        },
        Theme {
            name: "baroque-gold",
            stage: Box::new(baroque_gold::BaroqueGold::new()),
        },
        Theme {
            name: "retro-8bit",
            stage: Box::new(retro_8bit::Retro8bit::new()),
        },
        Theme {
            name: "ukiyo-e",
            stage: Box::new(ukiyo_e::UkiyoE::new()),
        },
        Theme {
            name: "glyph-rain",
            stage: Box::new(glyph_rain::GlyphRain::new()),
        },
        Theme {
            name: "tilt-shift-diorama",
            stage: Box::new(tilt_shift_diorama::TiltShiftDiorama::new()),
        },
        Theme {
            name: "savanna-silhouette",
            stage: Box::new(savanna_silhouette::SavannaSilhouette::new()),
        },
        Theme {
            name: "arctic-aurora",
            stage: Box::new(arctic_aurora::ArcticAurora::new()),
        },
        Theme {
            name: "orbital-station",
            stage: Box::new(orbital_station::OrbitalStation::new()),
        },
        Theme {
            name: "desert-dunes",
            stage: Box::new(desert_dunes::DesertDunes::new()),
        },
        Theme {
            name: "papercraft",
            stage: Box::new(papercraft::Papercraft::new()),
        },
        Theme {
            name: "bio-cell",
            stage: Box::new(bio_cell::BioCell::new()),
        },
        Theme {
            name: "oil-meadow",
            stage: Box::new(oil_meadow::OilMeadow::new()),
        },
        Theme {
            name: "moonlit-graveyard",
            stage: Box::new(moonlit_graveyard::MoonlitGraveyard::new()),
        },
        Theme {
            name: "candy-land",
            stage: Box::new(candy_land::CandyLand::new()),
        },
        Theme {
            name: "cave-wall",
            stage: Box::new(cave_wall::CaveWall::new()),
        },
        Theme {
            name: "marble-hall",
            stage: Box::new(marble_hall::MarbleHall::new()),
        },
        Theme {
            name: "lowpoly-peaks",
            stage: Box::new(lowpoly_peaks::LowpolyPeaks::new()),
        },
        Theme {
            name: "thermal",
            stage: Box::new(thermal::Thermal::new()),
        },
        Theme {
            name: "clay-stopmotion",
            stage: Box::new(clay_stopmotion::ClayStopmotion::new()),
        },
        Theme {
            name: "pastel-vapour",
            stage: Box::new(pastel_vapour::PastelVapour::new()),
        },
        Theme {
            name: "xray",
            stage: Box::new(xray::Xray::new()),
        },
        Theme {
            name: "kaleidoscope",
            stage: Box::new(kaleidoscope::Kaleidoscope::new()),
        },
        Theme {
            name: "knitted-wool",
            stage: Box::new(knitted_wool::KnittedWool::new()),
        },
        Theme {
            name: "deep-nebula",
            stage: Box::new(deep_nebula::DeepNebula::new()),
        },
        Theme {
            name: "zen-garden",
            stage: Box::new(zen_garden::ZenGarden::new()),
        },
        Theme {
            name: "watercolour",
            stage: Box::new(watercolour::Watercolour::new()),
        },
        Theme {
            name: "night-vision",
            stage: Box::new(night_vision::NightVision::new()),
        },
        Theme {
            name: "pcb-city",
            stage: Box::new(pcb_city::PcbCity::new()),
        },
        Theme {
            name: "lava-lamp",
            stage: Box::new(lava_lamp::LavaLamp::new()),
        },
        Theme {
            name: "roman-mosaic",
            stage: Box::new(roman_mosaic::RomanMosaic::new()),
        },
        Theme {
            name: "flipbook-bw",
            stage: Box::new(flipbook_bw::FlipbookBw::new()),
        },
        Theme {
            name: "pencil",
            stage: Box::new(pencil::Pencil::new()),
        },
        Theme {
            name: "topographic",
            stage: Box::new(topographic::Topographic::new()),
        },
        Theme {
            name: "sumi-e",
            stage: Box::new(sumi_e::SumiE::new()),
        },
        Theme {
            name: "ascii-terminal",
            stage: Box::new(ascii_terminal::AsciiTerminal::new()),
        },
        Theme {
            name: "bokeh-macro",
            stage: Box::new(bokeh_macro::BokehMacro::new()),
        },
        Theme {
            name: "crystal-geode",
            stage: Box::new(crystal_geode::CrystalGeode::new()),
        },
        Theme {
            name: "glitch",
            stage: Box::new(glitch::Glitch::new()),
        },
        Theme {
            name: "wireframe-grid",
            stage: Box::new(wireframe_grid::WireframeGrid::new()),
        },
    ])
}

/// When each world is on screen during the worlds phase, as a run of cuts.
///
/// The cuts follow one speed curve ([`cuts_per_second`]) from the first world to a cut a frame, so
/// the whole phase is a single build-up: the speed always rises, gently through the middle and
/// ever more steeply towards the end. The first run shows every theme once in running order; the
/// finale carries straight on, re-picking worlds until they blur together.
pub struct Schedule {
    cuts: Vec<Cut>,
    first_run: usize,
}

/// One cut: when it starts and the theme it shows.
struct Cut {
    start: f32,
    theme: usize,
}

impl Schedule {
    /// The step between the finale's picks in running order; coprime with the theme count, so it
    /// visits every theme before repeating one.
    const FINALE_STRIDE: usize = 23;

    pub fn new(count: usize) -> Self {
        if count == 0 {
            return Self {
                cuts: Vec::new(),
                first_run: 0,
            };
        }
        let start = Phase::Worlds.start();
        let themes = (0..count).chain((0..).map(move |i| (i * Self::FINALE_STRIDE + 5) % count));
        let cuts: Vec<Cut> = cut_starts(Phase::Worlds.end() - start)
            .into_iter()
            .zip(themes)
            .map(|(since, theme)| Cut {
                start: start + since,
                theme,
            })
            .collect();
        let first_run = count.min(cuts.len());
        Self { cuts, first_run }
    }

    /// The first cut of the finale: the first to show a world again.
    pub fn finale_cut(&self) -> usize {
        self.first_run
    }

    /// The cut on screen at `time`, and the seconds since it came on. Cuts are numbered from 0;
    /// the first run's cut `i` shows theme `i`.
    pub fn at(&self, time: f32) -> Option<(usize, f32)> {
        if !(Phase::Worlds.start()..Phase::Worlds.end()).contains(&time) {
            return None;
        }
        let index = self.cuts.iter().rposition(|cut| cut.start <= time)?;
        Some((index, time - self.cuts[index].start))
    }

    /// How many cuts there are.
    pub fn cut_count(&self) -> usize {
        self.cuts.len()
    }

    /// The theme the cut at `index` shows.
    ///
    /// # Panics
    ///
    /// Panics if there is no cut at `index`.
    pub fn theme(&self, index: usize) -> usize {
        self.cuts[index].theme
    }

    /// When the cut at `index` comes on and goes off.
    ///
    /// # Panics
    ///
    /// Panics if there is no cut at `index`.
    pub fn slot(&self, index: usize) -> Range<f32> {
        let end = self
            .cuts
            .get(index + 1)
            .map_or(Phase::Worlds.end(), |cut| cut.start);
        self.cuts[index].start..end
    }
}

/// When each cut starts over `length` seconds of the speed curve: the next comes once the speed,
/// added up since the last, makes one cut.
fn cut_starts(length: f32) -> Vec<f32> {
    // Far finer than a frame, so a start is out by much less than one.
    const STEP: f64 = 1.0 / 6000.0;
    let length = f64::from(length);
    let mut starts = vec![0.0_f64];
    let mut passed = 0.0;
    for i in 0..(length / STEP).ceil() as usize {
        let from = i as f64 * STEP;
        let speed = cuts_per_second(from + STEP / 2.0);
        let next = passed + speed * STEP;
        while next >= starts.len() as f64 {
            starts.push(from + (starts.len() as f64 - passed) / speed);
        }
        passed = next;
    }
    // A last sliver too short to be a frame joins the cut before it.
    if starts
        .last()
        .is_some_and(|&last| length - last < 0.5 / FASTEST)
    {
        starts.pop();
    }
    starts.into_iter().map(|start| start as f32).collect()
}

/// The speed the worlds change at, `since` seconds into their phase. One smooth curve: the
/// speed's rate of growth is a term that dies away, easing out of the opening, plus one that grows
/// exponentially and takes over towards the end.
fn cuts_per_second(since: f64) -> f64 {
    // Fitted by least squares so that, of 56 worlds, the first is up for 2.2 s (the user judged
    // that the right longest), the last has gone 34.5 s in, a cut a frame is reached 43.5 s in,
    // and the speed is then doubling about every 0.63 s. The curve's natural logarithm is
    // OPENING at its start; SETTLING and SETTLES shape the first term, SURGE and SURGES the
    // second, which is SURGE a second at TURN.
    const OPENING: f64 = -0.9419;
    const SETTLING: f64 = 0.1431;
    const SETTLES: f64 = 14.674;
    const SURGE: f64 = 0.04321;
    const SURGES: f64 = 2.786;
    const TURN: f64 = 34.5;
    let settling = SETTLING * SETTLES * (1.0 - (-since / SETTLES).exp());
    let surge = SURGE * SURGES * (((since - TURN) / SURGES).exp() - (-TURN / SURGES).exp());
    (OPENING + settling + surge).exp().min(FASTEST)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn length(slot: Range<f32>) -> f32 {
        slot.end - slot.start
    }

    const FRAME: f32 = 1.0 / 60.0;

    #[test]
    fn the_worlds_speed_up_all_the_way_from_the_first_to_a_cut_a_frame() {
        let schedule = Schedule::new(56);
        let cuts: Vec<f32> = (0..schedule.cut_count())
            .map(|i| length(schedule.slot(i)))
            .collect();
        // No cut is longer than the one before, and none comes as a sudden step.
        assert!(cuts.windows(2).all(|pair| pair[1] <= pair[0] + 1e-3));
        assert!(cuts.windows(2).all(|pair| pair[1] >= pair[0] * 0.75));
        // Nor does the speed level off: until the cuts are a few frames long, each is clearly
        // shorter than the one four before it.
        assert!(
            cuts.windows(5)
                .filter(|run| run[4] > 3.0 * FRAME)
                .all(|run| run[4] < run[0] * 0.99)
        );
        // The picture ends on a stretch of single frames.
        let frames: f32 = cuts
            .iter()
            .rev()
            .take_while(|&&cut| cut < 1.2 * FRAME)
            .sum();
        assert!(frames >= 0.85, "{frames}");
    }

    #[test]
    fn the_first_run_shows_every_theme_once_each_long_enough_to_read() {
        let schedule = Schedule::new(56);
        assert_eq!(schedule.finale_cut(), 56);
        assert!((0..56).all(|i| schedule.theme(i) == i));
        assert!((length(schedule.slot(0)) - 2.2).abs() < 0.05);
        assert!((0..56).all(|i| length(schedule.slot(i)) >= 0.33));
        assert!((schedule.slot(56).start - (Phase::Worlds.start() + 34.5)).abs() < 0.05);
        assert_eq!(schedule.at(Phase::Worlds.start()), Some((0, 0.0)));
        assert_eq!(schedule.at(Phase::Worlds.start() - 1.0), None);
    }

    #[test]
    fn the_finale_repicks_worlds_until_the_phase_ends() {
        let schedule = Schedule::new(56);
        let (first, last) = (schedule.finale_cut(), schedule.cut_count() - 1);
        assert!((first..=last).all(|i| schedule.theme(i) != schedule.theme(i - 1)));
        assert!((first..=last).all(|i| schedule.theme(i) < 56));
        assert_eq!(schedule.slot(last).end, Phase::Worlds.end());
    }
}

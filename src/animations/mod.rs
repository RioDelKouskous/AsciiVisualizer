pub mod matrix;
pub mod fire;
pub mod waves;
pub mod plasma;
pub mod christmas;
pub mod aurora;
pub mod nebula;
pub mod starfall;
pub mod hollow;
pub mod singularity;
pub mod solstice;
pub mod abyss;
pub mod metropolis;
pub mod cloudspire;
pub mod pressure;
pub mod paleoreef;
pub mod tempest;
pub mod reach;
pub mod bloom;
pub mod yokai;
pub mod rooftops;
pub mod amethyst;
pub mod train_station;
pub mod balatro;
pub mod origin;
pub mod eclipse;
pub mod cityfall;
pub mod fallout;
pub mod dead_channel;
pub mod flood;
pub mod carmine_eye;
pub mod new_worlds;
pub mod deluxe;
pub mod ton618;
pub mod long_hour;
pub mod white_space;

use crate::engine::Animation;
use crate::engine::renderer::Look;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AnimationKind {
    Matrix,
    Fire,
    Waves,
    Plasma,
    Christmas,
    Aurora,
    Nebula,
    Starfall,
    Hollow,
    Singularity,
    Solstice,
    Abyss,
    Metropolis,
    Cloudspire,
    Pressure,
    Paleoreef,
    Tempest,
    Reach,
    Bloom,
    Yokai,
    Rooftops,
    Amethyst,
    TrainStation,
    Balatro,
    Origin,
    Eclipse,
    Cityfall,
    Fallout,
    DeadChannel,
    Flood,
    CarmineEye,
    Rainline,
    SunkenCathedral,
    Emberfall,
    LiminalArchive,
    MilkyWay,
    Ton618,
    FairyFountain,
    TheLongHour,
    WhiteSpace,
}

impl AnimationKind {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Matrix => "Matrix Rain",
            Self::Fire => "Fire",
            Self::Waves => "Waves",
            Self::Plasma => "Plasma",
            Self::Christmas => "Winter Wonderland",
            Self::Aurora => "Aurora Borealis",
            Self::Nebula => "Nebula",
            Self::Starfall => "Starfall",
            Self::Hollow => "The Hollow",
            Self::Singularity => "Singularity",
            Self::Solstice => "Solstice",
            Self::Abyss => "Abyss",
            Self::Metropolis => "Metropolis",
            Self::Cloudspire => "Cloudspire",
            Self::Pressure => "Pressure",
            Self::Paleoreef => "Paleoreef",
            Self::Tempest => "Tempest",
            Self::Reach => "Reach",
            Self::Bloom => "Bloom",
            Self::Yokai => "Yokai",
            Self::Rooftops => "Rooftops",
            Self::Amethyst => "Amethyst",
            Self::TrainStation => "Train Station",
            Self::Balatro => "Balatro",
            Self::Origin => "THE ORIGIN",
            Self::Eclipse => "Eclipse",
            Self::Cityfall => "Cityfall",
            Self::Fallout => "Nuclear Fallout",
            Self::DeadChannel => "Dead Channel",
            Self::Flood => "The Flood",
            Self::CarmineEye => "Carmine Eye",
            Self::Rainline => "Rainline",
            Self::SunkenCathedral => "Sunken Cathedral",
            Self::Emberfall => "Emberfall",
            Self::LiminalArchive => "Liminal Archive",
            Self::MilkyWay => "The Milky Way",
            Self::Ton618 => "TON 618",
            Self::FairyFountain => "Fairy Fountain",
            Self::TheLongHour => "The Long Hour",
            Self::WhiteSpace => "WHITE SPACE",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            Self::Matrix => "Digital falling characters",
            Self::Fire => "Procedural flame simulation",
            Self::Waves => "Flowing wave patterns",
            Self::Plasma => "Animated color fields",
            Self::Christmas => "A peaceful snowy Christmas night",
            Self::Aurora => "Flowing northern lights across a polar night",
            Self::Nebula => "Deep space and cosmic clouds",
            Self::Starfall => "Falling stars. Something hides among them...",
            Self::Hollow => "An eerie forest of dead trees beneath a crescent moon",
            Self::Singularity => "A black hole surrounded by a glowing accretion disk",
            Self::Solstice => "A beautiful pink-orange sunset over a tropical beach",
            Self::Abyss => "A sight of the underwater creatures",
            Self::Metropolis => "A huge city which reveals its true form at night",
            Self::Cloudspire => "A needle-topped skyscraper above a sunlit ocean of clouds",
            Self::Pressure => "A mysterious signal from the depths",
            Self::Paleoreef => "An ancient fossil resting beneath a living reef",
            Self::Tempest => "A storm capable of destroying whatever is in its way",
            Self::Reach => "Reach out for the peace thy fate has given you",
            Self::Bloom => "The two sides of perfection",
            Self::Yokai => "An entrance to a Japanese haven",
            Self::Rooftops => "Like an asylum of items (CHANCE OF MOYAI)",
            Self::Amethyst => "A geode of wonders",
            Self::TrainStation => "Seems like that train is lagging...",
            Self::Balatro => "Is that Jimbo?",
            Self::Origin => "A hidden celestial world beyond the final frontier",
            Self::Eclipse => "A dead sun over a crimson wasteland",
            Self::Cityfall => "A quiet office above a clickable night skyline",
            Self::Fallout => "A dusty exclusion zone beneath faint radioactive haze",
            Self::DeadChannel => "An abandoned broadcast tower beneath a dying signal",
            Self::Flood => "A derelict installation swallowed by a living alien infestation",
            Self::CarmineEye => "A living crimson eye that follows your gaze",
            Self::Rainline => "A rain-soaked neon megacity with shifting canal reflections and a broadcast tower",
            Self::SunkenCathedral => "Ancient stone ruins reclaimed by coral, kelp and a living reef beneath the sea",
            Self::Emberfall => "A living stratovolcano with a glowing caldera, lava falls and rising ash",
            Self::LiminalArchive => "An endless yellow-lit corridor beyond the familiar internet",
            Self::MilkyWay => "A vast, tilted spiral galaxy with glowing arms and a living core",
            Self::Ton618 => "An ultramassive quasar with a gravitationally lensed accretion disk",
            Self::FairyFountain => "A sunlit meadow hides an ancient fountain blooming with fairy light",
            Self::TheLongHour => "A colossal clock tower keeps time over an endless rust-red desert",
            Self::WhiteSpace => "A silent monochrome dreamscape of graphite, memories and familiar objects",
        }
    }

    /// Backdrop and shadow lift for this world. Worlds that paint their own
    /// background (or rely on pure black) are left untouched.
    pub fn look(&self) -> Look {
        let (top, bottom, lift): ([u8; 3], [u8; 3], f32) = match self {
            Self::Matrix => ([2, 8, 6], [4, 16, 10], 1.0),
            Self::Fire => ([6, 6, 12], [34, 12, 6], 1.0),
            Self::Waves => ([4, 8, 18], [4, 22, 34], 0.9),
            Self::Plasma => ([10, 6, 20], [16, 7, 28], 0.9),
            Self::Christmas => ([6, 10, 28], [16, 22, 40], 0.86),
            Self::Aurora => ([3, 7, 20], [6, 20, 28], 0.9),
            Self::Nebula => ([6, 4, 18], [14, 6, 24], 0.8),
            Self::Starfall => ([3, 5, 16], [10, 14, 32], 0.8),
            Self::Hollow => ([8, 10, 20], [18, 20, 28], 0.68),
            Self::Solstice => ([24, 10, 30], [40, 18, 22], 0.82),
            Self::Abyss => ([4, 18, 32], [1, 4, 10], 0.85),
            Self::Metropolis => ([6, 9, 24], [20, 14, 28], 0.9),
            Self::Cloudspire => ([8, 18, 40], [30, 28, 42], 0.9),
            Self::Paleoreef => ([4, 20, 30], [3, 10, 18], 0.88),
            Self::Tempest => ([16, 18, 26], [6, 9, 16], 0.8),
            Self::Reach => ([6, 6, 14], [18, 6, 14], 0.9),
            Self::Bloom => ([8, 6, 18], [8, 16, 14], 0.86),
            Self::Yokai => ([10, 6, 20], [24, 8, 16], 0.86),
            Self::Rooftops => ([8, 13, 30], [28, 22, 30], 1.0),
            Self::Amethyst => ([8, 5, 16], [20, 10, 30], 0.95),
            Self::Balatro => ([18, 8, 16], [8, 12, 28], 0.68),
            Self::Eclipse => ([14, 3, 6], [26, 6, 4], 0.95),
            Self::Cityfall => ([4, 8, 20], [18, 18, 32], 0.62),
            Self::Fallout => ([16, 18, 10], [26, 28, 12], 0.74),
            Self::DeadChannel => ([10, 8, 16], [22, 14, 20], 0.78),
            Self::Flood => ([6, 12, 8], [12, 18, 8], 0.8),
            Self::Rainline => ([6, 10, 22], [12, 20, 32], 0.9),
            Self::SunkenCathedral => ([3, 20, 28], [2, 8, 14], 0.92),
            Self::Emberfall => ([10, 5, 10], [30, 10, 6], 0.85),
            Self::TheLongHour => ([12, 9, 20], [30, 18, 12], 0.85),
            _ => return Look::PLAIN,
        };
        Look { backdrop: Some((top, bottom)), lift }
    }

    pub fn create(&self) -> Box<dyn Animation> {
        match self {
            Self::Matrix => Box::new(matrix::Matrix::new(80, 40)),
            Self::Fire => Box::new(fire::Fire::new(80, 40)),
            Self::Waves => Box::new(waves::Waves::new(80, 40)),
            Self::Plasma => Box::new(plasma::Plasma::new(80, 40)),
            Self::Christmas => Box::new(christmas::Christmas::new(80, 40)),
            Self::Aurora => Box::new(aurora::Aurora::new(80, 40)),
            Self::Nebula => Box::new(nebula::Nebula::new(80, 40)),
            Self::Starfall => Box::new(starfall::Starfall::new(80, 40)),
            Self::Hollow => Box::new(hollow::Hollow::new(80, 40)),
            Self::Singularity => Box::new(singularity::Singularity::new(80, 40)),
            Self::Solstice => Box::new(solstice::Solstice::new(80, 40)),
            Self::Abyss => Box::new(abyss::Abyss::new(80, 40)),
            Self::Metropolis => Box::new(metropolis::Metropolis::new()),
            Self::Cloudspire => Box::new(cloudspire::Cloudspire::new()),
            Self::Pressure => Box::new(pressure::Pressure::new()),
            Self::Paleoreef => Box::new(paleoreef::Paleoreef::new()),
            Self::Tempest => Box::new(tempest::Tempest::new()),
            Self::Reach => Box::new(reach::Reach::new()),
            Self::Bloom => Box::new(bloom::Bloom::new()),
            Self::Yokai => Box::new(yokai::Yokai::new()),
            Self::Rooftops => Box::new(rooftops::Rooftops::new()),
            Self::Amethyst => Box::new(amethyst::Amethyst::new()),
            Self::TrainStation => Box::new(train_station::TrainStation::new()),
            Self::Balatro => Box::new(balatro::Balatro::new()),
            Self::Origin => Box::new(origin::Origin::new()),
            Self::Eclipse => Box::new(eclipse::Eclipse::new()),
            Self::Cityfall => Box::new(cityfall::Cityfall::new()),
            Self::Fallout => Box::new(fallout::Fallout::new()),
            Self::DeadChannel => Box::new(dead_channel::DeadChannel::new()),
            Self::Flood => Box::new(flood::Flood::new()),
            Self::CarmineEye => Box::new(carmine_eye::CarmineEye::new()),
            Self::Rainline => Box::new(new_worlds::Rainline::new(80, 40)),
            Self::SunkenCathedral => Box::new(new_worlds::SunkenCathedral::new(80, 40)),
            Self::Emberfall => Box::new(new_worlds::Emberfall::new(80, 40)),
            Self::LiminalArchive => Box::new(deluxe::DeluxeScene::new(0)),
            Self::MilkyWay => Box::new(deluxe::DeluxeScene::new(1)),
            Self::Ton618 => Box::new(ton618::Ton618::new()),
            Self::FairyFountain => Box::new(deluxe::DeluxeScene::new(2)),
            Self::TheLongHour => Box::new(long_hour::LongHour::new(80, 40)),
            Self::WhiteSpace => Box::new(white_space::WhiteSpace::new(160, 90)),
        }
    }
}

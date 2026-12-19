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
pub mod tempest;
pub mod reach;
pub mod bloom;
pub mod yokai;
pub mod rooftops;
pub mod amethyst;
pub mod train_station;
pub mod balatro;
pub mod pressure;
pub mod paleoreef;

use crate::engine::Animation;

#[derive(Clone, Copy, PartialEq)]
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
    Tempest,
    Reach,
    Bloom,
    Yokai,
    Rooftops,
    Amethyst,
    TrainStation,
    Balatro,
    Pressure,
    Paleoreef,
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
            Self::Tempest => "Tempest",
            Self::Reach => "Reach",
            Self::Bloom => "Bloom",
            Self::Yokai => "Yokai",
            Self::Rooftops => "Rooftops",
            Self::Amethyst => "Amethyst",
            Self::TrainStation => "Train Station",
            Self::Balatro => "Balatro",
            Self::Pressure => "Pressure",
            Self::Paleoreef => "Paleoreef",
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
            Self::Starfall => "A shower of falling stars and glowing meteors.",
            Self::Hollow => "An eerie forest of dead trees beneath a crescent moon",
            Self::Singularity => "A black hole surrounded by a glowing accretion disk",
            Self::Solstice => "A beautiful pink-orange sunset over a tropical beach",
            Self::Abyss => "A sight of the underwater creatures",
            Self::Metropolis => "Huge city which you'll only see it's true form at night",
            Self::Cloudspire => "A needle-topped skyscraper above a sunlit ocean of clouds",
            Self::Pressure => "A rotating crystal held inside a glitching containment sigil",
            Self::Paleoreef => "An ancient dinosaur fossil reclaimed by a living reef",
            Self::Tempest => "A storm capable of destroying whatever is on it's way",
            Self::Reach => "Reach out for the peace thy fate has given you",
            Self::Bloom => "The two sides of perfection",
            Self::Yokai => "An entrance to a japanese haven",
            Self::Rooftops => "Like an... Asylum of items (CHANCE OF MOYAI)",
            Self::Amethyst => "Geode of wonders",
            Self::TrainStation => "Seems like that train is lagging...",
            Self::Balatro => "Is that Jimbo?",
        }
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
        }
    }
}

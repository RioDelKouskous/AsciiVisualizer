
pub mod matrix;
pub mod fire;
pub mod waves;
pub mod plasma;
pub mod christmas;
pub mod aurora;
pub mod nebula;
pub mod starfall;
pub mod hollow;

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
        }
    }
}
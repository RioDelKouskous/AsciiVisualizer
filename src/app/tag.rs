use crate::animations::AnimationKind;

/// Descriptive labels used by the environment library's tag filter.
/// Selecting multiple tags uses OR matching: an environment is shown when
/// it contains at least one of the selected tags.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tag {
    Abstract,
    Artistic,
    Atmospheric,
    Bright,
    Calm,
    City,
    Colorful,
    Cozy,
    Crystals,
    Cyberpunk,
    Dark,
    Dreamlike,
    Eerie,
    Emotional,
    Flowers,
    Hypnotic,
    Intense,
    Japanese,
    Monochrome,
    Nature,
    Night,
    Psychedelic,
    Relaxing,
    Seasonal,
    SciFi,
    Space,
    Storm,
    Underwater,
    Urban,
    Warm,
    Water,
    Mystery,
}

impl Tag {
    pub const ALL: [Tag; 32] = [
        Tag::Abstract,
        Tag::Artistic,
        Tag::Atmospheric,
        Tag::Bright,
        Tag::Calm,
        Tag::City,
        Tag::Colorful,
        Tag::Cozy,
        Tag::Crystals,
        Tag::Cyberpunk,
        Tag::Dark,
        Tag::Dreamlike,
        Tag::Eerie,
        Tag::Emotional,
        Tag::Flowers,
        Tag::Hypnotic,
        Tag::Intense,
        Tag::Japanese,
        Tag::Monochrome,
        Tag::Nature,
        Tag::Night,
        Tag::Psychedelic,
        Tag::Relaxing,
        Tag::Seasonal,
        Tag::SciFi,
        Tag::Space,
        Tag::Storm,
        Tag::Underwater,
        Tag::Urban,
        Tag::Warm,
        Tag::Water,
        Tag::Mystery,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Tag::Abstract => "Abstract",
            Tag::Artistic => "Artistic",
            Tag::Atmospheric => "Atmospheric",
            Tag::Bright => "Bright",
            Tag::Calm => "Calm",
            Tag::City => "City",
            Tag::Colorful => "Colorful",
            Tag::Cozy => "Cozy",
            Tag::Crystals => "Crystals",
            Tag::Cyberpunk => "Cyberpunk",
            Tag::Dark => "Dark",
            Tag::Dreamlike => "Dreamlike",
            Tag::Eerie => "Eerie",
            Tag::Emotional => "Emotional",
            Tag::Flowers => "Flowers",
            Tag::Hypnotic => "Hypnotic",
            Tag::Intense => "Intense",
            Tag::Japanese => "Japanese",
            Tag::Monochrome => "Monochrome",
            Tag::Nature => "Nature",
            Tag::Night => "Night",
            Tag::Psychedelic => "Psychedelic",
            Tag::Relaxing => "Relaxing",
            Tag::Seasonal => "Seasonal",
            Tag::SciFi => "Sci-Fi",
            Tag::Space => "Space",
            Tag::Storm => "Storm",
            Tag::Underwater => "Underwater",
            Tag::Urban => "Urban",
            Tag::Warm => "Warm",
            Tag::Water => "Water",
            Tag::Mystery => "Mystery",
        }
    }

    /// Muted accent colours keep tags readable without overpowering each card.
    pub const fn color(self) -> [u8; 3] {
        match self {
            Tag::Abstract | Tag::Psychedelic | Tag::Hypnotic => [171, 126, 222],
            Tag::Artistic | Tag::Emotional | Tag::Flowers => [220, 133, 174],
            Tag::Atmospheric | Tag::Dreamlike | Tag::Space => [125, 166, 225],
            Tag::Bright | Tag::Warm | Tag::Cozy | Tag::Seasonal => [224, 172, 112],
            Tag::Calm | Tag::Relaxing | Tag::Water | Tag::Underwater => [105, 190, 207],
            Tag::City | Tag::Urban | Tag::Night | Tag::Monochrome => [151, 171, 188],
            Tag::Colorful | Tag::Cyberpunk | Tag::SciFi => [116, 177, 222],
            Tag::Crystals => [177, 143, 226],
            Tag::Dark | Tag::Eerie | Tag::Mystery => [151, 137, 183],
            Tag::Intense | Tag::Storm => [210, 125, 123],
            Tag::Japanese | Tag::Nature => [130, 180, 139],
        }
    }
}

/// Every environment is mapped here, in one place, so the menu and future
/// tag-based features always use the same source of truth.
pub fn tags_for(kind: AnimationKind) -> &'static [Tag] {
    use Tag::*;

    match kind {
        AnimationKind::Matrix => &[Dark, SciFi, Cyberpunk],
        AnimationKind::Fire => &[Intense, Warm, Nature],
        AnimationKind::Waves => &[Calm, Nature, Water, Relaxing],
        AnimationKind::Plasma => &[Abstract, SciFi, Intense],
        AnimationKind::Christmas => &[Cozy, Seasonal, Nature, Relaxing],
        AnimationKind::Aurora => &[Calm, Nature, Space, Dreamlike],
        AnimationKind::Nebula => &[Calm, Space, Dreamlike, Abstract],
        AnimationKind::Starfall => &[Calm, Space, Dreamlike],
        AnimationKind::Hollow => &[Dark],
        AnimationKind::Singularity => &[Dark, Calm],
        AnimationKind::Solstice => &[Calm, Nature, Warm, Relaxing],
        AnimationKind::Abyss => &[Dark, Water, Underwater, Eerie],
        AnimationKind::Metropolis => &[City, Urban, Night, SciFi],
        AnimationKind::Cloudspire => &[Bright, Atmospheric, Dreamlike, Calm],
        AnimationKind::Pressure => &[Dark, Eerie, Mystery],
        AnimationKind::Paleoreef => &[Dark, Nature, Underwater, Eerie],
        AnimationKind::Tempest => &[Dark, Storm, Nature, Intense],
        AnimationKind::Reach => &[Artistic, Emotional, Nature],
        AnimationKind::Bloom => &[Nature, Flowers, Calm, Relaxing],
        AnimationKind::Yokai => &[Dark, Eerie, Japanese, Nature],
        AnimationKind::Rooftops => &[City, Urban, Bright, Relaxing],
        AnimationKind::Amethyst => &[Relaxing, Calm],
        AnimationKind::TrainStation => &[Monochrome, City, Calm, Atmospheric],
        AnimationKind::Balatro => &[Abstract, Psychedelic, Colorful, Hypnotic],
        AnimationKind::Origin => &[Bright, Space, Dreamlike, Mystery, Calm],
        AnimationKind::Eclipse => &[Dark, Intense, Eerie, Mystery, Atmospheric],
        AnimationKind::Cityfall => &[City, Urban, Night, Atmospheric, Intense],
        AnimationKind::Fallout => &[Dark, SciFi, Atmospheric, Intense, Mystery],
        AnimationKind::DeadChannel => &[Dark, SciFi, Atmospheric, Night, Mystery],
    }
}

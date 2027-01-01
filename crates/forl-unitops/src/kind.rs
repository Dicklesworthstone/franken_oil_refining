//! What a unit is (plan §16.2.1; BD-111): one of 25 kinds. What it works on is a tag beside the kind and makes no new one.

use forl_types::{UnitCardId, UnitId};

/// Names that are written the same everywhere: in a card's id, in a registry and on a page.
macro_rules! named {
    ($($(#[$meta:meta])* $name:ident { $($variant:ident = $text:literal,)* })*) => {$(
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        pub enum $name {
            $($variant,)*
        }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$variant,)*];

            #[must_use]
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $text,)*
                }
            }

            /// The one with exactly this name.
            #[must_use]
            pub fn parse(text: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|one| one.as_str() == text)
            }
        }
    )*};
}

named! {
    /// The name is the `<kind>` of a card's id, and in capitals the `<KIND>` of a unit's.
    UnitKind {
        Cdu = "cdu",
        Vdu = "vdu",
        Desalter = "desalter",
        GasPlant = "gasplant",
        Fcc = "fcc",
        Hcu = "hcu",
        Ht = "ht",
        Reformer = "reformer",
        Isom = "isom",
        Alky = "alky",
        Poly = "poly",
        Coker = "coker",
        Visb = "visb",
        Sda = "sda",
        Smr = "smr",
        Psa = "psa",
        Sru = "sru",
        Tgtu = "tgtu",
        Amine = "amine",
        Sws = "sws",
        Lube = "lube",
        AsphaltBlow = "asphaltblow",
        Tank = "tank",
        Header = "header",
        Flare = "flare",
    }

    /// What a hydrotreater treats.
    HtService {
        Naphtha = "naphtha",
        FccGasoline = "fcc-gasoline",
        Kero = "kero",
        Diesel = "diesel",
        Vgo = "vgo",
        Resid = "resid",
    }

    /// The step of a lube plant.
    LubeService {
        Extraction = "extraction",
        SolventDewax = "solvent-dewax",
        HydroDewax = "hydro-dewax",
        Hydrofinish = "hydrofinish",
    }

    /// What a header carries.
    HeaderKind {
        H2 = "h2",
        FuelGas = "fuel-gas",
        SteamHp = "steam-hp",
        SteamMp = "steam-mp",
        SteamLp = "steam-lp",
        Bfw = "bfw",
        Condensate = "condensate",
        CoolingWater = "cooling-water",
        Power = "power",
        Wastewater = "wastewater",
    }
}

impl UnitKind {
    /// The kind in a card's id. `None` for a card of something that is no unit, such as a splitter.
    #[must_use]
    pub fn of_card(card: &UnitCardId) -> Option<Self> {
        Self::parse(card.as_str().split(':').nth(1)?)
    }

    /// The kind in a unit's id, as in `SITE-000227/FCC-1`. `None` if its name is no kind.
    #[must_use]
    pub fn of_unit(unit: &UnitId) -> Option<Self> {
        let (_, local) = unit.as_str().split_once('/')?;
        let (name, _) = local.rsplit_once('-')?;
        Self::ALL
            .iter()
            .copied()
            .find(|kind| kind.as_str().to_ascii_uppercase() == name)
    }
}

/// What a unit of three of the kinds works on.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ServiceTag {
    Ht(HtService),
    Lube(LubeService),
    Header(HeaderKind),
}

impl ServiceTag {
    /// The only kind that the tag can stand beside.
    #[must_use]
    pub const fn kind(self) -> UnitKind {
        match self {
            Self::Ht(_) => UnitKind::Ht,
            Self::Lube(_) => UnitKind::Lube,
            Self::Header(_) => UnitKind::Header,
        }
    }
}

//! BD-031 honest fixture for `xtask lint refusals`: every site is registered, so the lint reports no finding and no
//! note. Never compiled: the lint reads it with `syn`.

use forl_types::Refusal;

pub(crate) const RAISED_BY: &str = "forl-store";
const MID_LOG: &str = "mid_log_corruption";

pub fn sites(offset: u64) -> String {
    let _ = Refusal::new(502, None, "forl-store", String::new());
    let _ = Refusal::new(304, Some("freeze_without_ruling"), "forl-store", String::new());
    let _ = Refusal::new(505, Some(MID_LOG), crate::RAISED_BY, String::new());
    format!("FORL-REF-505 corrupt journal at byte offset {offset}; never truncate")
}

pub enum StoreError {
    Stale,
    Corrupt { offset: u64 },
    Freeze,
    Io(std::io::Error),
}

impl StoreError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Stale => Some(502),
            Self::Corrupt { .. } => Some(505),
            Self::Freeze => Some(304),
            Self::Io(_) => None,
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Corrupt { .. } => Some(MID_LOG),
            Self::Freeze => Some("freeze_without_ruling"),
            _ => None,
        }
    }

    pub fn to_refusal(&self) -> Option<Refusal> {
        let code = self.refusal_code()?;
        Some(Refusal::new(self.refusal_code(), self.subcase(), RAISED_BY, format!("{code}")))
    }
}

pub struct CorruptJournal;

impl CorruptJournal {
    pub const CODE: u16 = 505;
    pub const SUBCASE: &'static str = "mid_log_corruption";
    pub const RAISED_BY: &'static str = "forl-store";
}

//! Typed §49.2 cadence, publication lag, history start, and access declarations derived
//! losslessly from each [`SourceCatalogRow`]'s verbatim RR5 CSV columns (BD-035).

use crate::catalogue::SourceCatalogRow;
use crate::licence::LicenceObligation;

/// Coarse publication cadence category (§49.2).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum CadenceKind {
    SubHourly,
    Hourly,
    Daily,
    Weekly,
    Monthly,
    Quarterly,
    Annual,
    MultiYear,
    EventDriven,
    AdHoc,
    StaticOneTime,
    Unknown,
}

/// Typed cadence declaration with the verbatim RR5 CSV string retained losslessly.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Cadence {
    pub primary: CadenceKind,
    pub raw: String,
}

/// Coarse upper bound on publication lag (§49.2).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum LagBound {
    Minutes(u64),
    Hours(u64),
    Days(u64),
    Months(u64),
    Years(u64),
    Unstated,
}

/// Typed publication-lag declaration with the verbatim RR5 CSV string retained losslessly.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PublicationLag {
    pub upper_bound: LagBound,
    pub raw: String,
}

/// Earliest history year extracted from `history_start` plus the verbatim CSV text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HistoryStart {
    pub earliest_year: Option<u16>,
    pub raw: String,
}

/// Primary retrieval mechanism (§49.2).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum AccessProtocol {
    RestApi,
    ArcGisFeatureServer,
    BulkDownload,
    WebPortal,
    FtpOrSftp,
    FoiaOrManual,
    Unknown,
}

/// Typed access declaration for a catalogued source (§49.2).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AccessDeclaration {
    pub primary_protocol: AccessProtocol,
    pub requires_key: bool,
    pub url: String,
    pub route: String,
    pub formats: Vec<String>,
}

fn parse_cadence_kind(raw: &str) -> CadenceKind {
    let low = raw.to_ascii_lowercase();
    if low.contains("5-min") || low.contains("15-min") || low.contains("sub-hourly") {
        CadenceKind::SubHourly
    } else if low.contains("hourly") || low.contains("real-time") || low.contains("nrt") {
        CadenceKind::Hourly
    } else if low.contains("daily") || low.contains("business day") {
        CadenceKind::Daily
    } else if low.contains("weekly") {
        CadenceKind::Weekly
    } else if low.contains("monthly") {
        CadenceKind::Monthly
    } else if low.contains("quarterly") {
        CadenceKind::Quarterly
    } else if low.contains("triennial")
        || low.contains("every 3")
        || low.contains("5-yr")
        || low.contains("biennial")
        || low.contains("multi-year")
    {
        CadenceKind::MultiYear
    } else if low.contains("annual") || low.contains("yearly") {
        CadenceKind::Annual
    } else if low.contains("event")
        || low.contains("incident")
        || low.contains("upon ")
        || low.contains("per ")
        || low.contains("release")
    {
        CadenceKind::EventDriven
    } else if low.contains("ad hoc")
        || low.contains("irregular")
        || low.contains("as needed")
        || low.contains("varies")
        || low.contains("periodic")
        || low.contains("revisit")
        || low.contains("refresh")
        || low.contains("continuous")
    {
        CadenceKind::AdHoc
    } else if low.contains("one-time")
        || low.contains("one time")
        || low.contains("static")
        || low.contains("frozen")
        || low.contains("discontinued")
        || low.contains("archived")
        || low.contains("single")
    {
        CadenceKind::StaticOneTime
    } else {
        CadenceKind::Unknown
    }
}

fn parse_lag_bound(raw: &str) -> LagBound {
    let low = raw.to_ascii_lowercase();
    let first_num = |needle: &str| -> Option<u64> {
        let idx = low.find(needle)?;
        let prefix = &low[..idx];
        let digits: String = prefix
            .chars()
            .rev()
            .skip_while(|c| !c.is_ascii_digit())
            .take_while(|c| c.is_ascii_digit())
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        digits.parse::<u64>().ok()
    };
    if let Some(n) = first_num(" min") {
        LagBound::Minutes(n)
    } else if let Some(n) = first_num(" h") {
        LagBound::Hours(n)
    } else if let Some(n) = first_num(" hour") {
        LagBound::Hours(n)
    } else if let Some(n) = first_num(" day") {
        LagBound::Days(n)
    } else if let Some(n) = first_num(" week") {
        LagBound::Days(n.saturating_mul(7))
    } else if let Some(n) = first_num(" month") {
        LagBound::Months(n)
    } else if let Some(n) = first_num(" mo") {
        LagBound::Months(n)
    } else if let Some(n) = first_num(" yr") {
        LagBound::Years(n)
    } else if let Some(n) = first_num(" year") {
        LagBound::Years(n)
    } else if low.contains("m-2") {
        LagBound::Months(2)
    } else if low.contains("m-1") {
        LagBound::Months(1)
    } else {
        LagBound::Unstated
    }
}

fn parse_earliest_year(raw: &str) -> Option<u16> {
    let bytes = raw.as_bytes();
    let mut best: Option<u16> = None;
    for win in bytes.windows(4) {
        if win.iter().all(u8::is_ascii_digit)
            && let Ok(text) = std::str::from_utf8(win)
            && let Ok(year) = text.parse::<u16>()
            && (1700..=2100).contains(&year)
        {
            best = Some(best.map_or(year, |prev| prev.min(year)));
        }
    }
    best
}

fn parse_protocol(route: &str, format: &str, url: &str) -> AccessProtocol {
    let combined = format!(
        "{} {} {}",
        route.to_ascii_lowercase(),
        format.to_ascii_lowercase(),
        url.to_ascii_lowercase()
    );
    if combined.contains("featureserver") || combined.contains("arcgis") {
        AccessProtocol::ArcGisFeatureServer
    } else if combined.contains("/v2/")
        || combined.contains("/api/")
        || combined.contains("api ")
        || combined.contains("rest ")
        || combined.contains("wds")
        || combined.contains("sdmx")
        || combined.contains("odata")
    {
        AccessProtocol::RestApi
    } else if combined.contains("ftp://") || combined.contains("sftp") {
        AccessProtocol::FtpOrSftp
    } else if combined.contains("foia") || combined.contains("public records request") {
        AccessProtocol::FoiaOrManual
    } else if combined.contains(".zip")
        || combined.contains(".csv")
        || combined.contains(".xls")
        || combined.contains(".xlsx")
        || combined.contains(".pdf")
        || combined.contains("bulk")
        || combined.contains("download")
        || combined.contains("shapefile")
        || combined.contains("geojson")
    {
        AccessProtocol::BulkDownload
    } else if combined.contains("http://") || combined.contains("https://") {
        AccessProtocol::WebPortal
    } else {
        AccessProtocol::Unknown
    }
}

fn split_formats(raw: &str) -> Vec<String> {
    raw.split([';', ','])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

impl SourceCatalogRow {
    /// Typed §49.2 publication cadence derived from the `frequency` column.
    #[must_use]
    pub fn cadence(&self) -> Cadence {
        let raw = self.csv("frequency").unwrap_or("").to_owned();
        Cadence {
            primary: parse_cadence_kind(&raw),
            raw,
        }
    }

    /// Typed §49.2 publication lag derived from the `publication_lag` column.
    #[must_use]
    pub fn publication_lag(&self) -> PublicationLag {
        let raw = self.csv("publication_lag").unwrap_or("").to_owned();
        PublicationLag {
            upper_bound: parse_lag_bound(&raw),
            raw,
        }
    }

    /// Typed §49.2 history start derived from the `history_start` column.
    #[must_use]
    pub fn history_start(&self) -> HistoryStart {
        let raw = self.csv("history_start").unwrap_or("").to_owned();
        HistoryStart {
            earliest_year: parse_earliest_year(&raw),
            raw,
        }
    }

    /// Typed §49.2 access declaration derived from `url`, `api_or_download_route`, `format`, and obligations.
    #[must_use]
    pub fn access(&self) -> AccessDeclaration {
        let url = self.csv("url").unwrap_or("").to_owned();
        let route = self.csv("api_or_download_route").unwrap_or("").to_owned();
        let format_raw = self.csv("format").unwrap_or("");
        let requires_key = self
            .obligations
            .iter()
            .any(|o| matches!(o, LicenceObligation::KeyRequired(_)))
            || route.to_ascii_lowercase().contains("api key")
            || route.to_ascii_lowercase().contains("map_key");
        AccessDeclaration {
            primary_protocol: parse_protocol(&route, format_raw, &url),
            requires_key,
            url,
            route,
            formats: split_formats(format_raw),
        }
    }
}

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

fn lag_rank_minutes(b: LagBound) -> Option<u128> {
    match b {
        LagBound::Minutes(n) => Some(u128::from(n)),
        LagBound::Hours(n) => Some(u128::from(n).saturating_mul(60)),
        LagBound::Days(n) => Some(u128::from(n).saturating_mul(60 * 24)),
        LagBound::Months(n) => Some(u128::from(n).saturating_mul(60 * 24 * 31)),
        LagBound::Years(n) => Some(u128::from(n).saturating_mul(60 * 24 * 366)),
        LagBound::Unstated => None,
    }
}

fn parse_lag_bound(raw: &str) -> LagBound {
    let low = raw.to_ascii_lowercase();
    let bytes = low.as_bytes();
    let mut best: Option<LagBound> = None;

    let mut consider = |cand: LagBound| {
        best = match (best, lag_rank_minutes(cand)) {
            (None, Some(_)) => Some(cand),
            (Some(prev), Some(c_min)) => {
                if lag_rank_minutes(prev).is_none_or(|p_min| c_min > p_min) {
                    Some(cand)
                } else {
                    Some(prev)
                }
            }
            (prev, None) => prev,
        };
    };

    // Scan strictly adjacent `<number>[+][whitespace/-]<whole-word unit>` pairs so words like
    // "historical" or "held" never masquerade as "h" (hours) and calendar years never leak into lags.
    let mut i = 0;
    while i < bytes.len() {
        if !bytes[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        // Skip numbers that are part of a date like 2026-11-24 or an identifier like ST39 / 6-Q.
        let prev_is_alnum = i > 0 && bytes[i - 1].is_ascii_alphanumeric();
        let start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        let end = i;
        if prev_is_alnum {
            continue;
        }
        let Ok(mut n) = low[start..end].parse::<u64>() else {
            continue;
        };
        // Handle decimal lags like "~1.5 months" by consuming the fractional digits and rounding
        // up to a conservative integer upper bound (so ".5 months" is never parsed as 5 months).
        if i < bytes.len()
            && bytes[i] == b'.'
            && i + 1 < bytes.len()
            && bytes[i + 1].is_ascii_digit()
        {
            i += 1;
            let mut has_nonzero_frac = false;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                if bytes[i] != b'0' {
                    has_nonzero_frac = true;
                }
                i += 1;
            }
            if has_nonzero_frac {
                n = n.saturating_add(1);
            }
        }
        // Skip optional '+' and whitespace (or single hyphen right before a unit like "60-day").
        let mut j = i;
        if j < bytes.len() && bytes[j] == b'+' {
            j += 1;
        }
        let mut sep = j;
        while sep < bytes.len() && bytes[sep].is_ascii_whitespace() {
            sep += 1;
        }
        if sep == j && sep < bytes.len() && bytes[sep] == b'-' {
            sep += 1;
        }
        let unit_start = sep;
        let mut unit_end = unit_start;
        while unit_end < bytes.len() && bytes[unit_end].is_ascii_alphabetic() {
            unit_end += 1;
        }
        if unit_end == unit_start {
            continue;
        }
        // Reject calendar years (e.g., "2026 file") and bare range numbers before another digit.
        let unit = &low[unit_start..unit_end];
        let cand = match unit {
            "min" | "mins" | "minute" | "minutes" => Some(LagBound::Minutes(n)),
            "h" | "hr" | "hrs" | "hour" | "hours" => Some(LagBound::Hours(n)),
            "d" | "day" | "days" => Some(LagBound::Days(n)),
            "wk" | "wks" | "week" | "weeks" => Some(LagBound::Days(n.saturating_mul(7))),
            "mo" | "mos" | "month" | "months" => Some(LagBound::Months(n)),
            "qtr" | "qtrs" | "quarter" | "quarters" => Some(LagBound::Months(n.saturating_mul(3))),
            "yr" | "yrs" | "year" | "years" => Some(LagBound::Years(n)),
            _ => None,
        };
        if let Some(c) = cand {
            consider(c);
        }
    }

    let has_token = |tok: &str| -> bool {
        let mut search = 0usize;
        while let Some(rel) = low[search..].find(tok) {
            let pos = search + rel;
            let after = pos + tok.len();
            let left_ok = pos == 0 || !bytes[pos - 1].is_ascii_alphanumeric();
            let right_ok = after == bytes.len() || !bytes[after].is_ascii_alphanumeric();
            if left_ok && right_ok {
                return true;
            }
            search = pos + 1;
        }
        false
    };
    if has_token("m-2") {
        consider(LagBound::Months(2));
    }
    if has_token("m-1") {
        consider(LagBound::Months(1));
    }
    best.unwrap_or(LagBound::Unstated)
}

fn parse_earliest_year(raw: &str) -> Option<u16> {
    let bytes = raw.as_bytes();
    let mut best: Option<u16> = None;
    for i in 0..bytes.len().saturating_sub(3) {
        let win = &bytes[i..i + 4];
        if !win.iter().all(u8::is_ascii_digit) {
            continue;
        }
        // Require non-digit boundaries so 5+ digit numbers (e.g. 20250101, 18005) are not sliced.
        let left_ok = i == 0 || !bytes[i - 1].is_ascii_digit();
        let right_ok = i + 4 == bytes.len() || !bytes[i + 4].is_ascii_digit();
        if !left_ok || !right_ok {
            continue;
        }
        if let Ok(text) = std::str::from_utf8(win)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lag_parser_handles_whole_words_decimals_quarters_and_multi_clause_max() {
        assert_eq!(parse_lag_bound("14 days; held"), LagBound::Days(14));
        assert_eq!(
            parse_lag_bound("monthly by end of following month; quarterly ~6+ months"),
            LagBound::Months(6)
        );
        assert_eq!(
            parse_lag_bound("~1.5 months (Oct-2026 released 2026-11-16)"),
            LagBound::Months(2)
        );
        assert_eq!(parse_lag_bound("~1-2 quarters"), LagBound::Months(6));
        assert_eq!(
            parse_lag_bound("NRT <=3 h; RT <=30 min; URT US/Canada"),
            LagBound::Hours(3)
        );
        assert_eq!(parse_lag_bound("5 days; M-2"), LagBound::Months(2));
        assert_eq!(parse_lag_bound("AM-2026"), LagBound::Unstated);
    }

    #[test]
    fn earliest_year_requires_non_digit_boundaries() {
        assert_eq!(parse_earliest_year("20250101"), None);
        assert_eq!(parse_earliest_year("18005"), None);
        assert_eq!(
            parse_earliest_year("id=18005; series starts 1986-01-02 (archive 1990)"),
            Some(1986)
        );
    }
}

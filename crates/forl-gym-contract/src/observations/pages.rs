//! Bounded pages of one frozen actor projection (§35.5, BD-159.2).
//!
//! This pure helper does not authenticate snapshots, citations, seats or wakes.
//! Its caller must supply a trusted projection and check the authenticated seat
//! and exact issued logical wake before every continuation. A row-offset cursor
//! has meaning only inside that host-held frozen projection. No live timeline,
//! evaluator head or unreleased observation participates in these page bytes.

use super::{ActorSnapshot, ObservationCitation, encode_value};
use crate::{ChannelId, ChannelValue, MAX_DELTA_BYTES, ObsDelta};
use forl_claim::KnowledgeState;
use forl_types::{AsOf, AxisStamp, Digest32, Encoder, SeatId, SimTimeNs, TimeAxis, WorldId};
use std::sync::Arc;

const PAGE_DOMAIN: &str = "forl.observation-page.provisional.v1";
const PAGES_DOMAIN: &str = "forl.frozen-observation-pages.provisional.v1";

/// Immutable construction and delivery bounds. The byte limit includes the
/// entire page envelope inside `ObsDelta::payload`, not only the channel rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObservationPageLimits {
    max_delta_bytes: u32,
    max_channels: usize,
    max_pages: usize,
}

impl ObservationPageLimits {
    pub fn new(
        max_delta_bytes: u32,
        max_channels: usize,
        max_pages: usize,
    ) -> Result<Self, ObservationPageError> {
        if max_delta_bytes == 0
            || max_delta_bytes > MAX_DELTA_BYTES
            || max_channels == 0
            || max_pages == 0
            || u64::try_from(max_channels).is_err()
            || u64::try_from(max_pages).is_err()
        {
            return Err(ObservationPageError::InvalidLimits);
        }
        Ok(Self {
            max_delta_bytes,
            max_channels,
            max_pages,
        })
    }

    pub const fn max_delta_bytes(self) -> u32 {
        self.max_delta_bytes
    }

    pub const fn max_channels(self) -> usize {
        self.max_channels
    }

    pub const fn max_pages(self) -> usize {
        self.max_pages
    }
}

impl Default for ObservationPageLimits {
    fn default() -> Self {
        Self {
            max_delta_bytes: MAX_DELTA_BYTES,
            max_channels: 4096,
            max_pages: 4096,
        }
    }
}

/// Structural/size errors, not authority refusals. Indices avoid copying an
/// arbitrarily long malformed channel name into an error before bounding it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ObservationPageError {
    InvalidLimits,
    ChannelLimit { actual: usize, limit: usize },
    CitationLimit { actual: usize, limit: usize },
    PageLimit { limit: usize },
    ProjectionWorldMismatch,
    DuplicateChannel { row: usize },
    DuplicateCitation { citation: usize },
    OrphanCitation { citation: usize },
    MissingCitation { row: usize },
    UnexpectedCitation { row: usize },
    StampWorldMismatch { row: usize },
    StampBeyondCutoff { row: usize },
    PendingWorldMismatch { row: usize },
    HeaderTooLarge { max_delta_bytes: u32 },
    RowTooLarge { row: usize, max_delta_bytes: u32 },
    PageTooLarge { max_delta_bytes: u32 },
    SizeOverflow,
    InvalidCursor { cursor: u64 },
}

/// One delivered actor-safe page. Its typed rows and citations are the same
/// rows carried by `delta`; no undisclosed remainder is held in this DTO.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObservationPage {
    binding: Digest32,
    cursor: u64,
    snapshot: ActorSnapshot,
    delta: ObsDelta,
}

impl ObservationPage {
    pub const fn binding(&self) -> Digest32 {
        self.binding
    }

    /// Start offset of this page inside its logical wake's frozen projection.
    pub const fn cursor(&self) -> u64 {
        self.cursor
    }

    /// Only this continuation may follow the page. The final delta still names
    /// the end offset, but that offset does not issue an additional empty page.
    pub fn next_cursor(&self) -> Option<u64> {
        self.delta.truncated().then_some(self.delta.cursor())
    }

    pub fn world(&self) -> &WorldId {
        self.snapshot.world()
    }

    pub fn seat(&self) -> &SeatId {
        self.snapshot.seat()
    }

    pub fn query(&self) -> &AsOf<SimTimeNs> {
        self.snapshot.query()
    }

    pub fn channels(&self) -> &[(ChannelId, ChannelValue)] {
        self.snapshot.channels()
    }

    pub fn citations(&self) -> &[ObservationCitation] {
        self.snapshot.citations()
    }

    pub fn delta(&self) -> &ObsDelta {
        &self.delta
    }
}

#[derive(Clone)]
struct PageSpan {
    start: usize,
    end: usize,
    citation_start: usize,
    citation_end: usize,
    delta: ObsDelta,
}

/// Host-held immutable pages of a full projection at one logical wake.
///
/// Construction encodes each bounded row once. Reads binary-search precomputed
/// boundaries and copy only the returned page; they do not re-encode or clone
/// the full snapshot. Deliberately no `Debug`: the host must deliver only an
/// `ObservationPage`, not accidentally dump its undisclosed remainder.
///
/// This is a paged full projection. It does not claim to compute an observation
/// diff, invalidate prior cards or implement the mandatory obligation inbox.
#[derive(Clone)]
pub struct FrozenObservationPages {
    snapshot: ActorSnapshot,
    binding: Digest32,
    limits: ObservationPageLimits,
    pages: Arc<[PageSpan]>,
    digest: Digest32,
}

impl FrozenObservationPages {
    pub fn new(
        snapshot: ActorSnapshot,
        binding: Digest32,
        limits: ObservationPageLimits,
    ) -> Result<Self, ObservationPageError> {
        let cap = limits.max_delta_bytes as usize;
        if snapshot.channels().len() > limits.max_channels {
            return Err(ObservationPageError::ChannelLimit {
                actual: snapshot.channels().len(),
                limit: limits.max_channels,
            });
        }
        if snapshot.citations().len() > limits.max_channels {
            return Err(ObservationPageError::CitationLimit {
                actual: snapshot.citations().len(),
                limit: limits.max_channels,
            });
        }
        // Check variable header text before allocating its encoded copy.
        if snapshot
            .world()
            .as_str()
            .len()
            .saturating_add(snapshot.seat().as_str().len())
            > cap
        {
            return Err(ObservationPageError::HeaderTooLarge {
                max_delta_bytes: limits.max_delta_bytes,
            });
        }
        if !matches!(snapshot.query().axis(), TimeAxis::Sim(world) if world == snapshot.world()) {
            return Err(ObservationPageError::ProjectionWorldMismatch);
        }
        let header_len = page_header(&snapshot, binding, limits, 0, 0, false)
            .into_bytes()
            .len();
        if page_len(header_len, 0)? > cap {
            return Err(ObservationPageError::HeaderTooLarge {
                max_delta_bytes: limits.max_delta_bytes,
            });
        }
        let citation_offsets = validate_projection(&snapshot, cap, limits.max_delta_bytes)?;
        let mut pages = Vec::new();
        let mut body = Vec::new();
        let mut start = 0;
        for (row, (channel, value)) in snapshot.channels().iter().enumerate() {
            let citation =
                snapshot.citations()[citation_offsets[row]..citation_offsets[row + 1]].first();
            let encoded = encode_row(channel, value, citation);
            if page_len(header_len, encoded.len())? > cap {
                return Err(ObservationPageError::RowTooLarge {
                    row,
                    max_delta_bytes: limits.max_delta_bytes,
                });
            }
            let candidate = body
                .len()
                .checked_add(encoded.len())
                .ok_or(ObservationPageError::SizeOverflow)?;
            if page_len(header_len, candidate)? > cap {
                push_page(
                    &mut pages,
                    &snapshot,
                    binding,
                    limits,
                    &citation_offsets,
                    start,
                    row,
                    true,
                    &body,
                )?;
                start = row;
                body.clear();
            }
            body.extend_from_slice(&encoded);
        }
        // An empty projection has one complete header-only page at cursor 0.
        push_page(
            &mut pages,
            &snapshot,
            binding,
            limits,
            &citation_offsets,
            start,
            snapshot.channels().len(),
            false,
            &body,
        )?;
        let mut identity = Encoder::new();
        identity.field(PAGES_DOMAIN.as_bytes());
        identity.field(&limits.max_delta_bytes.to_le_bytes());
        identity.field(&(limits.max_channels as u64).to_le_bytes());
        identity.field(&(limits.max_pages as u64).to_le_bytes());
        for page in &pages {
            identity.field(Digest32::of(PAGE_DOMAIN, page.delta.payload()).as_bytes());
        }
        let digest = Digest32::of(PAGES_DOMAIN, &identity.into_bytes());
        Ok(Self {
            snapshot,
            binding,
            limits,
            pages: pages.into(),
            digest,
        })
    }

    /// A position is accepted only at a previously computed page boundary.
    /// Authentication and current-wake checks belong to the calling host.
    pub fn page(&self, cursor: u64) -> Result<ObservationPage, ObservationPageError> {
        let index = self
            .pages
            .binary_search_by_key(&cursor, |page| page.start as u64)
            .map_err(|_| ObservationPageError::InvalidCursor { cursor })?;
        let page = &self.pages[index];
        Ok(ObservationPage {
            binding: self.binding,
            cursor,
            snapshot: self.part(page),
            delta: page.delta.clone(),
        })
    }

    /// What one page shows. A projection that fits on one page is that page.
    fn part(&self, page: &PageSpan) -> ActorSnapshot {
        let whole = &self.snapshot;
        if page.start == 0 && page.end == whole.channels().len() {
            return whole.clone();
        }
        ActorSnapshot::shown(
            whole.world().clone(),
            whole.seat().clone(),
            whole.query().clone(),
            whole.channels()[page.start..page.end].to_vec(),
            whole.citations()[page.citation_start..page.citation_end].to_vec(),
        )
    }

    /// A host-side content digest of the visible frozen pages and limits. It
    /// confers no authority and is not included as a hidden-state commitment.
    pub const fn digest(&self) -> Digest32 {
        self.digest
    }

    pub const fn limits(&self) -> ObservationPageLimits {
        self.limits
    }

    pub fn channel_count(&self) -> usize {
        self.snapshot.channels().len()
    }

    pub fn page_count(&self) -> usize {
        self.pages.len()
    }
}

fn validate_projection(
    snapshot: &ActorSnapshot,
    cap: usize,
    max_delta_bytes: u32,
) -> Result<Vec<usize>, ObservationPageError> {
    for (row, pair) in snapshot.channels().windows(2).enumerate() {
        if pair[0].0 == pair[1].0 {
            return Err(ObservationPageError::DuplicateChannel { row: row + 1 });
        }
    }
    for (citation, pair) in snapshot.citations().windows(2).enumerate() {
        if pair[0].channel == pair[1].channel {
            return Err(ObservationPageError::DuplicateCitation {
                citation: citation + 1,
            });
        }
    }
    let mut citation = 0;
    let mut offsets = Vec::with_capacity(snapshot.channels().len().saturating_add(1));
    offsets.push(0);
    for (row, (channel, value)) in snapshot.channels().iter().enumerate() {
        if value.stamp.axis() != snapshot.query().axis() {
            return Err(ObservationPageError::StampWorldMismatch { row });
        }
        if value.stamp.available() > snapshot.query().available_through()
            || value.stamp.recorded() > snapshot.query().recorded_through()
        {
            return Err(ObservationPageError::StampBeyondCutoff { row });
        }
        let mut text_len = channel
            .as_str()
            .len()
            .saturating_add(snapshot.world().as_str().len())
            .saturating_add(value.stamp.vintage().map_or(0, |id| id.as_str().len()));
        match &value.state {
            KnowledgeState::Pending {
                expected_at: Some(at),
            } => {
                if at.axis() != snapshot.query().axis() {
                    return Err(ObservationPageError::PendingWorldMismatch { row });
                }
                // A published schedule may point into the future. Only its
                // axis must match; its expected time is not an observation's
                // availability cutoff.
                if let AxisStamp::Sim(stamp) = at {
                    text_len = text_len
                        .saturating_add(snapshot.world().as_str().len())
                        .saturating_add(stamp.vintage().map_or(0, |id| id.as_str().len()));
                }
            }
            KnowledgeState::Redacted { reason } => {
                text_len = text_len.saturating_add(reason.len());
            }
            _ => {}
        }
        if text_len > cap {
            return Err(ObservationPageError::RowTooLarge {
                row,
                max_delta_bytes,
            });
        }
        let next = snapshot.citations().get(citation);
        if next.is_some_and(|item| &item.channel < channel) {
            return Err(ObservationPageError::OrphanCitation { citation });
        }
        let has_citation = next.is_some_and(|item| &item.channel == channel);
        let needs_citation = matches!(
            &value.state,
            KnowledgeState::Known { .. } | KnowledgeState::Stale { .. }
        );
        if needs_citation && !has_citation {
            return Err(ObservationPageError::MissingCitation { row });
        }
        if !needs_citation && has_citation {
            return Err(ObservationPageError::UnexpectedCitation { row });
        }
        citation += usize::from(has_citation);
        offsets.push(citation);
    }
    if citation != snapshot.citations().len() {
        return Err(ObservationPageError::OrphanCitation { citation });
    }
    Ok(offsets)
}

fn encode_row(
    channel: &ChannelId,
    value: &ChannelValue,
    citation: Option<&ObservationCitation>,
) -> Vec<u8> {
    let mut row = Encoder::new();
    row.field(channel.as_str().as_bytes());
    encode_value(value, &mut row);
    row.field(&[u8::from(citation.is_some())]);
    if let Some(citation) = citation {
        // The enclosing row already names the channel; its exact value and
        // citation cannot be split across separate pages.
        row.field(&citation.key.sample.to_le_bytes());
        row.field(&citation.key.revision.to_le_bytes());
        row.field(citation.digest.as_bytes());
    }
    let mut framed = Encoder::new();
    framed.field(&row.into_bytes());
    framed.into_bytes()
}

fn page_header(
    snapshot: &ActorSnapshot,
    binding: Digest32,
    limits: ObservationPageLimits,
    start: u64,
    next: u64,
    truncated: bool,
) -> Encoder {
    let mut out = Encoder::new();
    out.field(PAGE_DOMAIN.as_bytes());
    out.field(binding.as_bytes());
    out.field(snapshot.world().as_str().as_bytes());
    out.field(snapshot.seat().as_str().as_bytes());
    out.field(b"Sim");
    out.field(&snapshot.query().available_through().0.to_le_bytes());
    out.field(&snapshot.query().recorded_through().0.to_le_bytes());
    out.field(&limits.max_delta_bytes.to_le_bytes());
    out.field(&start.to_le_bytes());
    out.field(&next.to_le_bytes());
    out.field(&[u8::from(truncated)]);
    out
}

fn page_len(header_len: usize, body_len: usize) -> Result<usize, ObservationPageError> {
    let mut length = body_len;
    let mut prefix_len = 1;
    while length >= 128 {
        length >>= 7;
        prefix_len += 1;
    }
    header_len
        .checked_add(prefix_len)
        .and_then(|length| length.checked_add(body_len))
        .ok_or(ObservationPageError::SizeOverflow)
}

#[allow(clippy::too_many_arguments)]
fn push_page(
    pages: &mut Vec<PageSpan>,
    snapshot: &ActorSnapshot,
    binding: Digest32,
    limits: ObservationPageLimits,
    citation_offsets: &[usize],
    start: usize,
    end: usize,
    truncated: bool,
    body: &[u8],
) -> Result<(), ObservationPageError> {
    if pages.len() == limits.max_pages {
        return Err(ObservationPageError::PageLimit {
            limit: limits.max_pages,
        });
    }
    let start_cursor = u64::try_from(start).map_err(|_| ObservationPageError::SizeOverflow)?;
    let next_cursor = u64::try_from(end).map_err(|_| ObservationPageError::SizeOverflow)?;
    let mut out = page_header(
        snapshot,
        binding,
        limits,
        start_cursor,
        next_cursor,
        truncated,
    );
    out.field(body);
    let delta = ObsDelta::new(
        out.into_bytes(),
        truncated,
        next_cursor,
        limits.max_delta_bytes,
    )
    .ok_or(ObservationPageError::PageTooLarge {
        max_delta_bytes: limits.max_delta_bytes,
    })?;
    pages.push(PageSpan {
        start,
        end,
        citation_start: citation_offsets[start],
        citation_end: citation_offsets[end],
        delta,
    });
    Ok(())
}

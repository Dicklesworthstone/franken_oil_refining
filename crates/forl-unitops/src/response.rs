//! First-order response to a zero-order-held setpoint with exact dead time (§16.5).
use forl_qty::det;
use forl_types::{C1Float, DecodeError, Decoder, Encoder, SimDurationNs, SimTimeNs, TimeRefusal};
use std::collections::VecDeque;

#[derive(Debug, PartialEq, Eq)]
pub enum ResponseError {
    InvalidTimeConstant,
    NegativeDeadTime,
    NonfiniteValue,
    TargetOverflow,
    PastTime,
    UnorderedSetpoints,
    HistoryCapacity,
    Time(TimeRefusal),
    Decode(DecodeError),
    InvalidCheckpoint,
}

#[derive(Debug, Clone, Copy)]
pub struct FopdtCard {
    gain: f64,
    time_constant: SimDurationNs,
    dead_time: SimDurationNs,
}

impl FopdtCard {
    pub fn new(
        gain: f64,
        time_constant: SimDurationNs,
        dead_time: SimDurationNs,
    ) -> Result<Self, ResponseError> {
        if !gain.is_finite() {
            return Err(ResponseError::NonfiniteValue);
        }
        if time_constant.0 <= 0 {
            return Err(ResponseError::InvalidTimeConstant);
        }
        if dead_time.0 < 0 {
            return Err(ResponseError::NegativeDeadTime);
        }
        Ok(Self {
            gain,
            time_constant,
            dead_time,
        })
    }

    fn target(&self, input: f64) -> Result<f64, ResponseError> {
        if !input.is_finite() {
            return Err(ResponseError::NonfiniteValue);
        }
        let target = self.gain * input;
        if !target.is_finite() {
            return Err(ResponseError::TargetOverflow);
        }
        Ok(canonical_zero(target))
    }

    /// Initial output and the setpoint already effective at this instant. The
    /// caller bounds the number of distinct future edges retained in memory.
    pub fn start(
        self,
        at: SimTimeNs,
        output: f64,
        active_input: f64,
        max_pending: usize,
    ) -> Result<FopdtResponse, ResponseError> {
        if !output.is_finite() {
            return Err(ResponseError::NonfiniteValue);
        }
        let target = self.target(active_input)?;
        Ok(FopdtResponse {
            card: self,
            now: at,
            anchor: at,
            anchor_output: canonical_zero(output),
            active_input: canonical_zero(active_input),
            target,
            max_pending,
            pending: VecDeque::new(),
        })
    }

    fn edge(&self, at: SimTimeNs, input: f64) -> Result<Edge, ResponseError> {
        Ok(Edge {
            effective: at
                .checked_add(self.dead_time)
                .map_err(ResponseError::Time)?,
            input: canonical_zero(input),
            target: self.target(input)?,
        })
    }
}

fn canonical_zero(value: f64) -> f64 {
    if value == 0.0 { 0.0 } else { value }
}

#[derive(Debug, Clone, Copy)]
struct Edge {
    effective: SimTimeNs,
    input: f64,
    target: f64,
}

#[derive(Debug, Clone)]
pub struct FopdtResponse {
    card: FopdtCard,
    now: SimTimeNs,
    // Keep the last setpoint edge as the integration origin. A read
    // or unrelated simulation step must not re-round the dynamical state.
    anchor: SimTimeNs,
    anchor_output: f64,
    active_input: f64,
    target: f64,
    max_pending: usize,
    pending: VecDeque<Edge>,
}

impl FopdtResponse {
    pub fn now(&self) -> SimTimeNs {
        self.now
    }

    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }

    pub fn output(&self) -> f64 {
        self.value_at(self.now)
    }

    fn value_at(&self, t: SimTimeNs) -> f64 {
        if t == self.anchor || self.anchor_output == self.target {
            return self.anchor_output;
        }
        // Subtract exact timestamps before converting the elapsed time. The
        // full span between two i64 instants fits i128, even across epoch zero.
        let elapsed = i128::from(t.0) - i128::from(self.anchor.0);
        let h = elapsed as f64 / self.card.time_constant.0 as f64;
        let (near, far, weight) = if h <= std::f64::consts::LN_2 {
            (self.anchor_output, self.target, -det::expm1(-h))
        } else {
            (self.target, self.anchor_output, det::exp(-h))
        };
        let delta = far - near;
        // Even opposite finite extremes have a finite convex combination.
        let value = if delta.is_finite() {
            weight.mul_add(delta, near)
        } else {
            (1.0 - weight).mul_add(near, weight * far)
        };
        canonical_zero(value.clamp(near.min(far), near.max(far)))
    }

    fn apply(&mut self, edge: Edge) {
        // Anchor once per effective command, including a repeated value. This
        // makes same-tick replacement identical whether it was queued ahead of
        // the clock or issued at the edge itself.
        self.anchor_output = self.value_at(edge.effective);
        self.anchor = edge.effective;
        self.active_input = edge.input;
        self.target = edge.target;
    }

    /// Accept commands in nondecreasing issue-time order. They may be queued
    /// ahead of the clock. At one timestamp the last command wins without
    /// consuming a second slot. An immediate edge needs no queue space.
    pub fn setpoint(&mut self, at: SimTimeNs, input: f64) -> Result<(), ResponseError> {
        if at < self.now {
            return Err(ResponseError::PastTime);
        }
        let edge = self.card.edge(at, input)?;
        if let Some(last) = self.pending.back_mut() {
            if edge.effective < last.effective {
                return Err(ResponseError::UnorderedSetpoints);
            }
            if edge.effective == last.effective {
                *last = edge;
                return Ok(());
            }
        }
        if edge.effective == self.now {
            self.apply(edge);
        } else {
            if self.pending.len() == self.max_pending {
                return Err(ResponseError::HistoryCapacity);
            }
            self.pending.push_back(edge);
        }
        Ok(())
    }

    /// Apply every effective edge through `end` in exact integer order. An edge
    /// at `end` sets the forcing for the next interval; the output is continuous.
    pub fn advance_to(&mut self, end: SimTimeNs) -> Result<f64, ResponseError> {
        if end < self.now {
            return Err(ResponseError::PastTime);
        }
        while self
            .pending
            .front()
            .is_some_and(|edge| edge.effective <= end)
        {
            let edge = self
                .pending
                .pop_front()
                .expect("the front edge was inspected");
            self.apply(edge);
        }
        self.now = end;
        Ok(self.output())
    }

    /// Portable checkpoint of the active exponential segment and all unapplied
    /// setpoints. A restart keeps the segment anchor even between two edges.
    pub fn checkpoint(&self) -> Vec<u8> {
        let mut out = Encoder::new();
        out.field(b"forl.fopdt.v1");
        C1Float::new(self.card.gain).encode(&mut out);
        out.field(&self.card.time_constant.0.to_le_bytes());
        out.field(&self.card.dead_time.0.to_le_bytes());
        out.field(&self.now.0.to_le_bytes());
        out.field(&self.anchor.0.to_le_bytes());
        C1Float::new(self.anchor_output).encode(&mut out);
        C1Float::new(self.active_input).encode(&mut out);
        out.field(&(self.pending.len() as u64).to_le_bytes());
        for edge in &self.pending {
            let issued = edge
                .effective
                .checked_sub(self.card.dead_time)
                .expect("an admitted effective edge has a representable issue time");
            out.field(&issued.0.to_le_bytes());
            C1Float::new(edge.input).encode(&mut out);
        }
        out.into_bytes()
    }

    /// Restore with the caller's current queue budget. Consume entries one at
    /// a time so a corrupt checkpoint cannot dictate an allocation size.
    pub fn resume(bytes: &[u8], max_pending: usize) -> Result<Self, ResponseError> {
        use ResponseError::{Decode, InvalidCheckpoint};
        let mut input = Decoder::new("forl.fopdt.v1", bytes);
        if input.field().map_err(Decode)? != b"forl.fopdt.v1" {
            return Err(InvalidCheckpoint);
        }
        let scalar = |d: &mut Decoder<'_>| C1Float::decode(d).map(|v| v.value()).map_err(Decode);
        let integer = |d: &mut Decoder<'_>| d.fixed().map(i64::from_le_bytes).map_err(Decode);
        let gain = scalar(&mut input)?;
        let tau = SimDurationNs(integer(&mut input)?);
        let delay = SimDurationNs(integer(&mut input)?);
        let card = FopdtCard::new(gain, tau, delay)?;
        let now = SimTimeNs(integer(&mut input)?);
        let anchor = SimTimeNs(integer(&mut input)?);
        let anchor_output = scalar(&mut input)?;
        let active_input = scalar(&mut input)?;
        let target = card.target(active_input)?;
        if anchor > now || !anchor_output.is_finite() {
            return Err(InvalidCheckpoint);
        }
        let mut state = Self {
            card,
            now,
            anchor,
            anchor_output,
            active_input,
            target,
            max_pending,
            pending: VecDeque::new(),
        };
        let count = u64::from_le_bytes(input.fixed().map_err(Decode)?);
        if count > max_pending as u64 {
            return Err(ResponseError::HistoryCapacity);
        }
        let mut last = now;
        for _ in 0..count {
            let at = SimTimeNs(integer(&mut input)?);
            let edge = card.edge(at, scalar(&mut input)?)?;
            if edge.effective <= last {
                return Err(InvalidCheckpoint);
            }
            last = edge.effective;
            state.pending.push_back(edge);
        }
        input.finish().map_err(Decode)?;
        Ok(state)
    }
}

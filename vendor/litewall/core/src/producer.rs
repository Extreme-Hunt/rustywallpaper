//! One bounded shared decode producer. Fan-out copies frame
//! references, never surfaces, pixels, reader requests or clocks.

use crate::coverage::Rect;
use crate::presenters::{OutputIdentity, PresenterIdentity};
use crate::traits::ResourceIdentity;
use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Weak};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ProducerToken {
    pub adapter: ResourceIdentity,
    pub producer: ResourceIdentity,
    pub epoch: u64,
    pub read: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AssetRevision {
    pub path: String,
    pub volume: u64,
    pub file: u64,
    pub size: u64,
    pub modified: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DecodeProfile {
    pub width: u32,
    pub height: u32,
    pub rate: u32,
    pub denominator: u32,
    pub codec: u32,
    pub profile: u32,
    pub subtype: u32,
    pub aperture: Rect,
    pub color: u32,
    pub stream: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProducerCompatibility {
    pub adapter: ResourceIdentity,
    pub device: u64,
    pub asset: AssetRevision,
    pub format: DecodeProfile,
    pub timeline: u64,
    pub epoch: u64,
    /// This slice supports only freeze-all/follow-running shared suspension.
    pub suspension: u32,
    pub rate_milli: u32,
}

pub struct Frame<P> {
    pub token: ProducerToken,
    pub sequence: u64,
    pub pts: i64,
    pub duration: i64,
    due: AtomicI64,
    pub payload: P,
}

impl<P> Frame<P> {
    pub fn due(&self) -> i64 {
        self.due.load(Ordering::Relaxed)
    }

    pub fn set_due(&self, value: i64) {
        self.due.store(value, Ordering::Relaxed);
    }
}

pub type FrameRef<P> = Arc<Frame<P>>;

struct Consumer<P> {
    key: PresenterIdentity,
    eligible: bool,
    blocked: bool,
    retiring: bool,
    consumed: u64,
    pending: Option<FrameRef<P>>,
    gpu: Option<FrameRef<P>>,
    gpu_key: Option<PresenterIdentity>,
}

fn same_frame<P>(a: &Option<FrameRef<P>>, b: &Option<FrameRef<P>>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        _ => false,
    }
}

pub struct ProducerFanout<P> {
    compatibility: ProducerCompatibility,
    token: ProducerToken,
    consumers: Vec<Consumer<P>>,
    last: HashMap<u64, PresenterIdentity>,
    arena: Vec<Weak<Frame<P>>>,
    latest: Option<FrameRef<P>>,
    /// User-facing decoded-frame budget (settings `buffered_frames`).
    /// Clamped to 1..=SURFACE_LIMIT: the limit is a hard safety cap,
    /// the budget is the user's RAM-vs-smoothness dial. Values above
    /// the limit never live because admission beyond it is
    /// unqualified; values below just stop the reader earlier.
    surface_budget: usize,
    request: Option<ProducerToken>,
    receipt: Option<ProducerToken>,
    sequence: u64,
    reads: u64,
    decoded: u64,
    high_water: usize,
}

impl<P> ProducerFanout<P> {
    /// Deliberately bounded development scope; larger decoder pool/fan-out
    /// admission requires qualification, not a guessed increase.
    pub const CONSUMER_LIMIT: usize = 8;
    pub const SURFACE_LIMIT: usize = 4;

    pub fn new(compatibility: ProducerCompatibility, producer: ResourceIdentity) -> Self {
        let token = ProducerToken {
            adapter: compatibility.adapter,
            producer,
            epoch: compatibility.epoch,
            read: 0,
        };
        assert!(
            token.adapter.id != 0
                && token.adapter.generation != 0
                && token.producer.id != 0
                && token.producer.generation != 0
                && compatibility.device != 0
                && compatibility.timeline != 0
                && token.epoch != 0
                && compatibility.suspension == 1,
            "invalid producer sharing domain"
        );
        Self {
            compatibility,
            token,
            consumers: Vec::new(),
            surface_budget: Self::SURFACE_LIMIT,
            last: HashMap::new(),
            arena: Vec::new(),
            latest: None,
            request: None,
            receipt: None,
            sequence: 0,
            reads: 0,
            decoded: 0,
            high_water: 0,
        }
    }

    pub fn token(&self) -> ProducerToken {
        self.token
    }

    pub fn latest_duration(&self, fallback: i64) -> i64 {
        self.latest
            .as_ref()
            .map(|frame| frame.duration)
            .unwrap_or(fallback)
    }

    pub fn compatibility(&self) -> &ProducerCompatibility {
        &self.compatibility
    }

    pub fn set_rate(&mut self, value: u32) {
        self.compatibility.rate_milli = value;
    }

    pub fn consumers(&self) -> impl Iterator<Item = &PresenterIdentity> {
        self.consumers.iter().map(|consumer| &consumer.key)
    }

    pub fn reads(&self) -> u64 {
        self.reads
    }

    pub fn decoded(&self) -> u64 {
        self.decoded
    }

    pub fn high_water(&self) -> usize {
        self.high_water
    }

    /// Live-change the decoded-frame budget. Lowering below the
    /// current live count simply pauses reads until frames drain;
    /// raising resumes them on the next request. Never beyond the
    /// hard SURFACE_LIMIT cap.
    pub fn set_surface_budget(&mut self, budget: u32) {
        self.surface_budget = (budget as usize).clamp(1, Self::SURFACE_LIMIT);
    }

    pub fn surface_budget(&self) -> usize {
        self.surface_budget
    }

    pub fn surfaces(&mut self) -> usize {
        self.arena.retain(|frame| frame.strong_count() != 0);
        // Give back the arena's high-water capacity: without this the
        // Vec keeps every slot it ever held and commit grows across
        // switches/restarts for the life of the process (measured:
        // peak commit 1.2 GB after days of mode changes vs 580 MB
        // cold). Shrink only when slack is large so steady-state
        // status polls don't thrash the allocator.
        if self.arena.capacity() > self.arena.len().saturating_mul(2).max(16) {
            self.arena.shrink_to_fit();
        }
        self.arena.len()
    }

    fn find(&mut self, key: PresenterIdentity) -> Option<&mut Consumer<P>> {
        self.consumers
            .iter_mut()
            .find(|consumer| consumer.key == key && !consumer.retiring)
    }

    pub fn attach(
        &mut self,
        key: PresenterIdentity,
        compatibility: &ProducerCompatibility,
    ) -> bool {
        if compatibility != &self.compatibility
            || key.adapter != self.token.adapter
            || key.producer != self.token.producer
            || key.output.id == 0
            || key.output.incarnation == 0
            || key.presenter == 0
            || self.consumers.len() >= Self::CONSUMER_LIMIT
        {
            return false;
        }
        if self
            .consumers
            .iter()
            .any(|consumer| consumer.key.output.id == key.output.id)
        {
            return false;
        }
        if let Some(last) = self.last.get(&key.output.id) {
            if key.output.incarnation < last.output.incarnation
                || (key.output.incarnation == last.output.incarnation
                    && key.presenter <= last.presenter)
            {
                return false;
            }
        }
        self.consumers.push(Consumer {
            key,
            eligible: false,
            blocked: false,
            retiring: false,
            consumed: 0,
            pending: None,
            gpu: None,
            gpu_key: None,
        });
        self.last.insert(key.output.id, key);
        true
    }

    /// Attaches a reveal consumer: the same output presenting again on this fanout
    /// (as the outgoing side of a transition) while it also consumes the incoming
    /// fanout. Consumers are keyed by output identity, so a second entry with the
    /// same output id but a different producer is allowed here — `attach` would
    /// reject it as a duplicate output. `latest()` still feeds the blit; `state`
    /// must be driven eligible for reads to flow.
    pub fn attach_reveal(
        &mut self,
        key: PresenterIdentity,
        compatibility: &ProducerCompatibility,
    ) -> bool {
        if compatibility != &self.compatibility
            || key.adapter != self.token.adapter
            || key.producer != self.token.producer
            || key.output.id == 0
            || key.output.incarnation == 0
            || key.presenter == 0
            || self.consumers.len() >= Self::CONSUMER_LIMIT
        {
            return false;
        }
        if self.consumers.iter().any(|consumer| consumer.key == key) {
            return true;
        }
        self.consumers.push(Consumer {
            key,
            eligible: true,
            blocked: false,
            retiring: false,
            consumed: 0,
            pending: None,
            gpu: None,
            gpu_key: None,
        });
        true
    }

    /// Detaches a reveal consumer added by `attach_reveal`.
    pub fn detach_reveal(&mut self, key: PresenterIdentity) -> bool {
        let Some(index) = self
            .consumers
            .iter()
            .position(|consumer| consumer.key == key)
        else {
            return false;
        };
        self.consumers.remove(index);
        true
    }

    pub fn pending(&mut self, key: PresenterIdentity) -> Option<FrameRef<P>> {
        self.find(key).and_then(|consumer| consumer.pending.clone())
    }

    pub fn pending_due(&mut self, key: PresenterIdentity) -> Option<i64> {
        self.find(key)
            .and_then(|consumer| consumer.pending.as_ref().map(|frame| frame.due()))
    }

    pub fn latest(&self) -> Option<FrameRef<P>> {
        self.latest.clone()
    }

    pub fn state(&mut self, key: PresenterIdentity, eligible: bool, blocked: bool) -> bool {
        let Some(consumer) = self.find(key) else {
            return false;
        };
        consumer.eligible = eligible;
        consumer.blocked = blocked;
        if !eligible || (blocked && !same_frame(&consumer.pending, &consumer.gpu)) {
            consumer.pending = None;
        }
        true
    }

    pub fn useful(&self) -> bool {
        self.consumers
            .iter()
            .any(|consumer| !consumer.retiring && consumer.eligible && !consumer.blocked)
    }

    /// A ready pending consumer is serviced before the native owner requests
    /// more data. Slow consumers may replace obsolete pending frames.
    pub fn wants_read(&self) -> bool {
        if self.request.is_some() {
            return false;
        }
        self.consumers.iter().any(|consumer| {
            !consumer.retiring
                && consumer.eligible
                && !consumer.blocked
                && consumer.pending.is_none()
        })
    }

    pub fn request(&mut self) -> Option<ProducerToken> {
        let active_surfaces = self.surfaces();
        if !self.wants_read() || active_surfaces >= self.surface_budget {
            return None;
        }
        self.receipt = None;
        self.reads += 1;
        let mut token = self.token;
        token.read = self.reads;
        self.request = Some(token);
        self.high_water = std::cmp::max(self.high_water, active_surfaces + 1);
        Some(token)
    }

    pub fn callback(&mut self, token: ProducerToken) -> bool {
        if self.request != Some(token)
            || token.adapter != self.token.adapter
            || token.producer != self.token.producer
            || token.epoch != self.token.epoch
        {
            return false;
        }
        self.receipt = Some(token);
        self.request = None;
        true
    }

    pub fn publish(
        &mut self,
        token: ProducerToken,
        payload: P,
        pts: i64,
        duration: i64,
        due: i64,
    ) -> Option<FrameRef<P>> {
        let active_surfaces = self.surfaces();
        if self.receipt != Some(token)
            || duration <= 0
            || due < 0
            || active_surfaces >= self.surface_budget
        {
            return None;
        }
        self.receipt = None;
        self.sequence += 1;
        let frame = Arc::new(Frame {
            token: self.token,
            sequence: self.sequence,
            pts,
            duration,
            due: AtomicI64::new(due),
            payload,
        });
        self.latest = Some(frame.clone());
        self.arena.push(Arc::downgrade(&frame));
        self.decoded += 1;
        self.high_water = std::cmp::max(self.high_water, active_surfaces + 1);
        for consumer in &mut self.consumers {
            let in_flight =
                consumer.pending.is_some() && same_frame(&consumer.pending, &consumer.gpu);
            if !consumer.retiring && consumer.eligible && !consumer.blocked && !in_flight {
                consumer.pending = Some(frame.clone());
            }
        }
        Some(frame)
    }

    pub fn rebase(&mut self, due: i64) {
        if let Some(latest) = &self.latest {
            latest.set_due(due);
        }
    }

    pub fn expire_latest(&mut self, now: i64, period: i64) {
        if !self.useful() {
            return;
        }
        let Some(latest) = self.latest.clone() else {
            return;
        };
        if now - latest.due() <= period {
            return;
        }
        for consumer in &mut self.consumers {
            if consumer
                .pending
                .as_ref()
                .is_some_and(|pending| Arc::ptr_eq(pending, &latest))
            {
                consumer.consumed = consumer.consumed.max(latest.sequence);
                consumer.pending = None;
            }
        }
        // GPU references still pin submitted work. A discarded producer-only
        // frame must not fill the budget and deadlock the next read.
        self.latest = None;
    }

    pub fn offer(&mut self, key: PresenterIdentity, now: i64, period: i64) -> bool {
        let Some(latest) = self.latest.clone() else {
            return false;
        };
        let token = self.token;
        let Some(consumer) = self.find(key) else {
            return false;
        };
        if !consumer.eligible
            || consumer.blocked
            || consumer.pending.is_some()
            || latest.token != token
            || consumer.consumed >= latest.sequence
            || now - latest.due() > period
        {
            return false;
        }
        consumer.pending = Some(latest);
        true
    }

    pub fn drop(&mut self, key: PresenterIdentity) -> bool {
        let Some(consumer) = self.find(key) else {
            return false;
        };
        if let Some(pending) = &consumer.pending {
            consumer.consumed = consumer.consumed.max(pending.sequence);
        }
        consumer.pending = None;
        true
    }

    pub fn submit(&mut self, key: PresenterIdentity, frame: FrameRef<P>) -> bool {
        let token = self.token;
        let Some(consumer) = self.find(key) else {
            return false;
        };
        if !consumer.eligible || consumer.blocked || consumer.gpu.is_some() {
            return false;
        }
        let Some(pending) = &consumer.pending else {
            return false;
        };
        if !Arc::ptr_eq(pending, &frame) || frame.token != token {
            return false;
        }
        consumer.gpu = Some(frame);
        consumer.gpu_key = Some(key);
        true
    }

    pub fn presented(&mut self, key: PresenterIdentity, sequence: u64) -> bool {
        let Some(consumer) = self.find(key) else {
            return false;
        };
        if consumer
            .pending
            .as_ref()
            .is_none_or(|pending| pending.sequence != sequence)
        {
            return false;
        }
        consumer.consumed = sequence;
        consumer.pending = None;
        true
    }

    pub fn complete(&mut self, key: PresenterIdentity, sequence: u64) -> bool {
        for consumer in &mut self.consumers {
            if let (Some(gpu), Some(gpu_key)) = (&consumer.gpu, &consumer.gpu_key) {
                if *gpu_key == key && gpu.sequence == sequence {
                    consumer.gpu = None;
                    consumer.gpu_key = None;
                    return true;
                }
            }
        }
        false
    }

    pub fn detach(&mut self, key: PresenterIdentity) -> bool {
        let Some(consumer) = self.find(key) else {
            return false;
        };
        consumer.retiring = true;
        consumer.eligible = false;
        consumer.pending = None;
        true
    }

    pub fn erase(&mut self, key: PresenterIdentity) -> bool {
        let Some(index) = self.consumers.iter().position(|consumer| {
            consumer.key == key && consumer.retiring && consumer.gpu.is_none()
        }) else {
            return false;
        };
        self.consumers.remove(index);
        true
    }

    pub fn advance(&mut self, producer: ResourceIdentity, epoch: u64) -> bool {
        if self.request.is_some()
            || epoch <= self.token.epoch
            || producer.id != self.token.producer.id
            || producer.generation <= self.token.producer.generation
        {
            return false;
        }
        if self
            .consumers
            .iter()
            .any(|consumer| consumer.pending.is_some() && consumer.eligible && !consumer.blocked)
        {
            return false;
        }
        self.token.producer = producer;
        self.token.epoch = epoch;
        self.compatibility.epoch = epoch;
        self.latest = None;
        self.receipt = None;
        for consumer in &mut self.consumers {
            if !consumer.retiring {
                consumer.key.producer = producer;
                consumer.pending = None;
            }
        }
        // Prior epoch GPU uses retain their original completion key.
        true
    }

    pub fn release_latest(&mut self) {
        self.latest = None;
    }

    pub fn consumer_output_ids(&self) -> impl Iterator<Item = OutputIdentity> + '_ {
        self.consumers.iter().map(|consumer| consumer.key.output)
    }

    /// Live consumer slots (presenters this fanout actually feeds,
    /// reveal entries included). Status reports this — the old
    /// hardcoded "2" predated multi-output and lied on 3 monitors.
    pub fn consumer_count(&self) -> usize {
        self.consumers.len()
    }
}

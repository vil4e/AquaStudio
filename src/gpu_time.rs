use std::sync::mpsc::{Receiver, TryRecvError, channel};
use wgpu::*;

pub(crate) struct Timer {
    set: QuerySet,
    resolve: Buffer,
    staging: Buffer,
    pending: Option<Receiver<bool>>,
    pub ms: Option<f32>,
}
impl Timer {
    pub fn new(d: &Device) -> Option<Self> {
        if !d.features().contains(Features::TIMESTAMP_QUERY) {
            return None;
        }
        let set = d.create_query_set(&QuerySetDescriptor {
            label: Some("Scene timestamps"),
            ty: QueryType::Timestamp,
            count: 2,
        });
        let buf = |usage| {
            d.create_buffer(&BufferDescriptor {
                label: None,
                usage,
                size: 16,
                mapped_at_creation: false,
            })
        };
        Some(Self {
            set,
            resolve: buf(BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC),
            staging: buf(BufferUsages::COPY_DST | BufferUsages::MAP_READ),
            pending: None,
            ms: None,
        })
    }
    pub fn poll(&mut self, queue: &Queue) {
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(true) => {
                    self.ms = self.staging.get_mapped_range(..).ok().and_then(|bytes| {
                        let start = u64::from_le_bytes(bytes[..8].try_into().ok()?);
                        let end = u64::from_le_bytes(bytes[8..16].try_into().ok()?);
                        Some(end.checked_sub(start)? as f32 * queue.get_timestamp_period() * 1e-6)
                    });
                    self.staging.unmap()
                }
                Err(TryRecvError::Empty) => return,
                _ => self.ms = None,
            }
            self.pending = None;
        }
    }
    pub fn writes(&self) -> Option<RenderPassTimestampWrites<'_>> {
        self.pending.is_none().then_some(RenderPassTimestampWrites {
            query_set: &self.set,
            beginning_of_pass_write_index: Some(0),
            end_of_pass_write_index: Some(1),
        })
    }
    pub fn resolve(&self, enc: &mut CommandEncoder) {
        if self.pending.is_none() {
            enc.resolve_query_set(&self.set, 0..2, &self.resolve, 0);
            enc.copy_buffer_to_buffer(&self.resolve, 0, &self.staging, 0, 16);
        }
    }
    pub fn map(&mut self) {
        if self.pending.is_some() {
            return;
        }
        let (tx, rx) = channel();
        self.staging.map_async(MapMode::Read, .., move |r| {
            let _ = tx.send(r.is_ok());
        });
        self.pending = Some(rx)
    }
}

//! Shared uniform buffers for the scene renderer.
//!
//! Every pass has one uniform block per shader stage, and an animated scene changes most of them
//! each frame. A `Queue::write_buffer` per block creates a staging buffer per block, which cost
//! more than the rest of the frame's CPU work on simple scenes. Blocks therefore live in a few
//! large buffers with a CPU copy, and a frame uploads each buffer's changed range once.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// One buffer holds the uniforms of every pass of most scenes.
const CHUNK_BYTES: u32 = 64 * 1024;

/// Hands out uniform blocks and uploads the ones that changed.
pub(crate) struct UniformArena {
    device: wgpu::Device,
    alignment: u32,
    chunks: RefCell<Vec<Rc<Chunk>>>,
}

struct Chunk {
    buffer: wgpu::Buffer,
    /// What the GPU buffer holds once the pending range is uploaded.
    contents: RefCell<Vec<u8>>,
    /// Byte range changed since the last upload.
    changed: Cell<Option<(u32, u32)>>,
    used: Cell<u32>,
    /// Released blocks as `(offset, size)`, reused by blocks of the same size.
    free: RefCell<Vec<(u32, u32)>>,
}

/// A uniform block inside one of the arena's buffers; released when dropped.
pub(crate) struct UniformBlock {
    chunk: Rc<Chunk>,
    offset: u32,
    size: u32,
}

impl UniformArena {
    pub(crate) fn new(device: &wgpu::Device) -> Self {
        Self {
            device: device.clone(),
            alignment: device.limits().min_uniform_buffer_offset_alignment.max(16),
            chunks: RefCell::new(Vec::new()),
        }
    }

    pub(crate) const fn device(&self) -> &wgpu::Device {
        &self.device
    }

    /// Returns a block of at least `bytes` bytes.
    pub(crate) fn alloc(&self, bytes: u32) -> UniformBlock {
        let size = bytes.max(16).next_multiple_of(self.alignment);
        let mut chunks = self.chunks.borrow_mut();
        for chunk in chunks.iter() {
            if let Some(offset) = chunk.take(size) {
                return UniformBlock {
                    chunk: Rc::clone(chunk),
                    offset,
                    size,
                };
            }
        }
        let capacity = size.max(CHUNK_BYTES);
        let chunk = Rc::new(Chunk {
            buffer: self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("we-stage-ubos"),
                size: u64::from(capacity),
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            contents: RefCell::new(vec![0; capacity as usize]),
            changed: Cell::new(None),
            used: Cell::new(size),
            free: RefCell::new(Vec::new()),
        });
        chunks.push(Rc::clone(&chunk));
        UniformBlock {
            chunk,
            offset: 0,
            size,
        }
    }

    /// Queues the changed ranges. Call before each submit that reads the blocks.
    pub(crate) fn upload(&self, queue: &wgpu::Queue) {
        for chunk in self.chunks.borrow().iter() {
            if let Some((start, end)) = chunk.changed.take() {
                queue.write_buffer(
                    &chunk.buffer,
                    u64::from(start),
                    &chunk.contents.borrow()[start as usize..end as usize],
                );
            }
        }
    }
}

impl Chunk {
    fn take(&self, size: u32) -> Option<u32> {
        let mut free = self.free.borrow_mut();
        if let Some(index) = free.iter().position(|(_, free_size)| *free_size == size) {
            return Some(free.swap_remove(index).0);
        }
        let offset = self.used.get();
        let end = offset + size;
        (end as usize <= self.contents.borrow().len()).then(|| {
            self.used.set(end);
            offset
        })
    }
}

impl UniformBlock {
    /// Replaces the start of the block with `bytes` (a multiple of four long); unchanged bytes
    /// are not uploaded again.
    pub(crate) fn write(&self, bytes: &[u8]) {
        assert!(bytes.len() <= self.size as usize, "uniform block overflow");
        let start = self.offset as usize;
        let mut contents = self.chunk.contents.borrow_mut();
        let block = &mut contents[start..start + bytes.len()];
        if *block == *bytes {
            return;
        }
        block.copy_from_slice(bytes);
        let written = (self.offset, self.offset + bytes.len() as u32);
        self.chunk.changed.set(Some(match self.chunk.changed.get() {
            Some((from, to)) => (from.min(written.0), to.max(written.1)),
            None => written,
        }));
    }

    pub(crate) fn binding(&self) -> wgpu::BindingResource<'_> {
        wgpu::BindingResource::Buffer(wgpu::BufferBinding {
            buffer: &self.chunk.buffer,
            offset: u64::from(self.offset),
            size: std::num::NonZeroU64::new(u64::from(self.size)),
        })
    }
}

impl Drop for UniformBlock {
    fn drop(&mut self) {
        self.chunk.free.borrow_mut().push((self.offset, self.size));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::{GpuContext, GpuContextConfig};

    #[test]
    fn blocks_are_disjoint_reused_and_uploaded_only_when_changed() {
        let config = GpuContextConfig::default();
        let gpu = GpuContext::new(GpuContext::create_instance(config), None, config)
            .expect("headless gpu");
        let arena = UniformArena::new(gpu.device());
        let first = arena.alloc(20);
        let second = arena.alloc(80);
        assert_eq!(second.offset, first.offset + first.size);
        assert_eq!(second.offset % arena.alignment, 0);

        first.write(&[1; 20]);
        second.write(&[2; 80]);
        assert_eq!(first.chunk.changed.get(), Some((0, second.offset + 80)));
        arena.upload(gpu.queue());
        first.write(&[1; 20]);
        assert_eq!(
            first.chunk.changed.get(),
            None,
            "same bytes, nothing to upload"
        );

        let (offset, size) = (first.offset, first.size);
        drop(first);
        let reused = arena.alloc(16);
        assert_eq!((reused.offset, reused.size), (offset, size));

        let large = arena.alloc(CHUNK_BYTES);
        assert_eq!(
            large.offset, 0,
            "a block that does not fit opens another buffer"
        );
        assert_eq!(arena.chunks.borrow().len(), 2);
    }
}

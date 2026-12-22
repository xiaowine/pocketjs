//! T153 scanout via the reserved DMA heap, DRM PRIME and a three-slot swapchain.
use drm::{
    buffer::{Buffer, DrmFourcc, Handle as GemHandle},
    control::{connector, crtc, framebuffer, Device as ControlDevice, Event, PageFlipFlags},
    Device,
};
use pocket_drivers::{
    BufferIdentity, DisplayDescriptor, DisplayError, DisplayOutput, DisplayRole, PixelFormat, Rect,
    Surface, Target, TargetOwnership, VsyncSource,
};
use std::{
    fs::{File, OpenOptions},
    io,
    num::NonZeroU32,
    os::fd::{AsFd, AsRawFd, BorrowedFd, RawFd},
    path::Path,
    ptr,
    time::{Duration, Instant},
};

struct Card(File);
impl AsFd for Card {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.0.as_fd()
    }
}
impl Device for Card {}
impl ControlDevice for Card {}

#[repr(C)]
struct DmaHeapAllocationData {
    len: u64,
    fd: u32,
    fd_flags: u32,
    heap_flags: u64,
}

#[repr(C)]
struct DmaBufSync {
    flags: u64,
}

#[repr(C)]
struct DrmPrimeHandle {
    handle: u32,
    flags: u32,
    fd: i32,
}

#[repr(C)]
struct DrmGemClose {
    handle: u32,
    pad: u32,
}

// Verified against T153 kernel/linux-5.10-origin/include/uapi/linux/{dma-heap.h,dma-buf.h}
const DMA_HEAP_IOCTL_ALLOC: libc::c_ulong = 0xC018_4800; // _IOWR('H', 0x00, 24)
const DMA_BUF_IOCTL_SYNC: libc::c_ulong = 0x4008_6200; // _IOW('b', 0x00, 8)
const DMA_BUF_SYNC_WRITE: u64 = 2;
const DMA_BUF_SYNC_END: u64 = 4;

const DRM_IOCTL_GEM_CLOSE: libc::c_ulong = 0x4008_6409; // _IOW('d', 0x09, 8)
const DRM_IOCTL_PRIME_FD_TO_HANDLE: libc::c_ulong = 0xC00C_642E; // _IOWR('d', 0x2E, 12)

struct PrimeBufMeta {
    size: (u32, u32),
    pitch: u32,
    handle: GemHandle,
}

impl Buffer for PrimeBufMeta {
    fn size(&self) -> (u32, u32) {
        self.size
    }
    fn format(&self) -> DrmFourcc {
        DrmFourcc::Xrgb8888
    }
    fn pitch(&self) -> u32 {
        self.pitch
    }
    fn handle(&self) -> GemHandle {
        self.handle
    }
}

struct PrimeSlot {
    dmabuf_fd: RawFd,
    gem_handle: u32,
    fb: framebuffer::Handle,
    ptr: *mut u8,
    len: usize,
    pitch: usize,
}

impl PrimeSlot {
    fn create(heap_fd: RawFd, card: &Card, size: [u32; 2]) -> io::Result<Self> {
        let pitch = (size[0] as usize) * 4;
        let len = pitch * (size[1] as usize);

        let mut alloc = DmaHeapAllocationData {
            len: len as u64,
            fd: 0,
            fd_flags: (libc::O_RDWR | libc::O_CLOEXEC) as u32,
            heap_flags: 0,
        };
        if unsafe { libc::ioctl(heap_fd, DMA_HEAP_IOCTL_ALLOC as _, &mut alloc) } != 0 {
            return Err(io::Error::last_os_error());
        }
        let dmabuf_fd = alloc.fd as RawFd;

        let ptr = unsafe {
            libc::mmap(
                ptr::null_mut(),
                len,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_SHARED,
                dmabuf_fd,
                0,
            )
        };
        if ptr == libc::MAP_FAILED {
            let err = io::Error::last_os_error();
            unsafe { libc::close(dmabuf_fd) };
            return Err(err);
        }
        unsafe {
            ptr::write_bytes(ptr as *mut u8, 0, len);
        }

        let mut prime = DrmPrimeHandle {
            handle: 0,
            flags: 0,
            fd: dmabuf_fd,
        };
        if unsafe {
            libc::ioctl(
                card.0.as_raw_fd(),
                DRM_IOCTL_PRIME_FD_TO_HANDLE as _,
                &mut prime,
            )
        } != 0
        {
            let err = io::Error::last_os_error();
            unsafe {
                libc::munmap(ptr, len);
                libc::close(dmabuf_fd);
            }
            return Err(err);
        }
        let Some(nz) = NonZeroU32::new(prime.handle) else {
            unsafe {
                libc::munmap(ptr, len);
                libc::close(dmabuf_fd);
            }
            return Err(io::Error::other("zero GEM handle from PRIME"));
        };
        let meta = PrimeBufMeta {
            size: (size[0], size[1]),
            pitch: pitch as u32,
            handle: GemHandle::from(nz),
        };
        let fb = match card.add_framebuffer(&meta, 24, 32) {
            Ok(fb) => fb,
            Err(err) => {
                let mut close = DrmGemClose {
                    handle: prime.handle,
                    pad: 0,
                };
                unsafe {
                    let _ = libc::ioctl(card.0.as_raw_fd(), DRM_IOCTL_GEM_CLOSE as _, &mut close);
                    libc::munmap(ptr, len);
                    libc::close(dmabuf_fd);
                }
                return Err(err);
            }
        };

        let slot = Self {
            dmabuf_fd,
            gem_handle: prime.handle,
            fb,
            ptr: ptr as *mut u8,
            len,
            pitch,
        };
        slot.flush_cache();
        Ok(slot)
    }

    #[inline]
    fn flush_cache(&self) {
        let sync = DmaBufSync {
            flags: DMA_BUF_SYNC_END | DMA_BUF_SYNC_WRITE,
        };
        unsafe {
            let _ = libc::ioctl(self.dmabuf_fd, DMA_BUF_IOCTL_SYNC as _, &sync);
        }
    }

    #[inline]
    fn as_mut_slice(&mut self) -> &mut [u8] {
        unsafe { std::slice::from_raw_parts_mut(self.ptr, self.len) }
    }

    fn destroy(self, card: &Card) {
        let _ = card.destroy_framebuffer(self.fb);
        let mut close = DrmGemClose {
            handle: self.gem_handle,
            pad: 0,
        };
        unsafe {
            let _ = libc::ioctl(card.0.as_raw_fd(), DRM_IOCTL_GEM_CLOSE as _, &mut close);
            libc::munmap(self.ptr as *mut _, self.len);
            libc::close(self.dmabuf_fd);
        }
    }
}

fn select_connector_crtc(
    card: &Card,
    size: [u32; 2],
) -> io::Result<(
    connector::Handle,
    crtc::Handle,
    drm::control::Mode,
    crtc::Info,
    Vec<connector::Handle>,
)> {
    let resources = card.resource_handles()?;
    let mut selected = None;
    'outer: for handle in resources.connectors() {
        let conn = card.get_connector(*handle, true)?;
        if conn.state() != connector::State::Connected {
            continue;
        }
        let Some(mode) = conn.modes().iter().copied().find(|m| {
            let (w, h) = m.size();
            [u32::from(w), u32::from(h)] == size
        }) else {
            continue;
        };
        for enc_h in conn.encoders() {
            let enc = card.get_encoder(*enc_h)?;
            if let Some(crtc_h) = enc.crtc().or_else(|| {
                resources
                    .filter_crtcs(enc.possible_crtcs())
                    .into_iter()
                    .next()
            }) {
                selected = Some((*handle, crtc_h, mode));
                break 'outer;
            }
        }
    }
    let (connector_h, crtc_h, mode) =
        selected.ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no matching DRM mode"))?;

    let old_crtc = card.get_crtc(crtc_h)?;
    let mut old_connectors = Vec::new();
    for handle in resources.connectors() {
        let c = card.get_connector(*handle, true)?;
        if c.current_encoder()
            .and_then(|e| card.get_encoder(e).ok())
            .and_then(|e| e.crtc())
            == Some(crtc_h)
        {
            old_connectors.push(*handle);
        }
    }
    Ok((connector_h, crtc_h, mode, old_crtc, old_connectors))
}

pub static EVENTS: std::sync::Mutex<Vec<(u32, u64)>> = std::sync::Mutex::new(Vec::new());
fn drain_page_flips(
    card: &Card,
    crtc_h: crtc::Handle,
    front: &mut usize,
    queued: &mut Option<usize>,
    block: bool,
) -> io::Result<()> {
    if queued.is_none() {
        return Ok(());
    }
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut wait_block = block;
    loop {
        let timeout_ms = if wait_block {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "DRM page flip timeout",
                ));
            }
            remaining.as_millis().min(i32::MAX as u128) as i32
        } else {
            0
        };
        let mut pfd = libc::pollfd {
            fd: card.0.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        let ready = unsafe { libc::poll(&mut pfd, 1, timeout_ms) };
        if ready < 0 {
            let err = io::Error::last_os_error();
            if err.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err(err);
        }
        if ready == 0 {
            if wait_block {
                continue;
            }
            return Ok(());
        }
        for ev in card.receive_events()? {
            if let Event::PageFlip(pf) = ev {
                if pf.crtc == crtc_h {
                    if let Some(q) = queued.take() {
                        *front = q;
                        EVENTS
                            .lock()
                            .unwrap()
                            .push((pf.frame, pf.duration.as_micros() as u64));
                    }
                    wait_block = false;
                }
            }
        }
        if queued.is_none() || !wait_block {
            return Ok(());
        }
    }
}

pub struct ZeroCopyDrmDisplay {
    card: Card,
    slots: Vec<PrimeSlot>,
    old_crtc: crtc::Info,
    old_connectors: Vec<connector::Handle>,
    size: [u32; 2],
    front: usize,
    queued: Option<usize>,
    draw: usize,
    sequence: u64,
    acquired: bool,
    failed: bool,
}

impl ZeroCopyDrmDisplay {
    pub fn open(card_path: impl AsRef<Path>, size: [u32; 2]) -> io::Result<Self> {
        let heap = OpenOptions::new()
            .read(true)
            .open("/dev/dma_heap/reserved")?;
        let card = Card(OpenOptions::new().read(true).write(true).open(card_path)?);
        let (connector_h, crtc_h, mode, old_crtc, old_connectors) =
            select_connector_crtc(&card, size)?;

        let mut slots = Vec::with_capacity(3);
        for _ in 0..3 {
            match PrimeSlot::create(heap.as_raw_fd(), &card, size) {
                Ok(s) => slots.push(s),
                Err(e) => {
                    for s in slots.drain(..) {
                        s.destroy(&card);
                    }
                    return Err(e);
                }
            }
        }
        drop(heap);

        if let Err(err) = card.set_crtc(
            crtc_h,
            Some(slots[0].fb),
            (0, 0),
            &[connector_h],
            Some(mode),
        ) {
            for slot in slots {
                slot.destroy(&card);
            }
            return Err(err);
        }

        Ok(Self {
            card,
            slots,
            old_crtc,
            old_connectors,
            size,
            front: 0,
            queued: None,
            draw: 1,
            sequence: 0,
            acquired: false,
            failed: false,
        })
    }

    pub fn buffer_count(&self) -> usize {
        self.slots.len()
    }
    pub fn finish(&mut self) -> io::Result<()> {
        drain_page_flips(
            &self.card,
            self.old_crtc.handle(),
            &mut self.front,
            &mut self.queued,
            true,
        )
    }

    fn pick_free_draw(&self) -> Option<usize> {
        (0..self.slots.len()).find(|&i| i != self.front && self.queued != Some(i))
    }
}

impl Drop for ZeroCopyDrmDisplay {
    fn drop(&mut self) {
        let _ = self.finish();
        if self
            .card
            .set_crtc(
                self.old_crtc.handle(),
                self.old_crtc.framebuffer(),
                self.old_crtc.position(),
                &self.old_connectors,
                self.old_crtc.mode(),
            )
            .is_err()
        {
            let _ = self
                .card
                .set_crtc(self.old_crtc.handle(), None, (0, 0), &[], None);
        }
        for slot in self.slots.drain(..) {
            slot.destroy(&self.card);
        }
    }
}

impl DisplayOutput for ZeroCopyDrmDisplay {
    type Token = u64;

    fn descriptor(&self) -> DisplayDescriptor {
        let mut d = DisplayDescriptor::new(
            DisplayRole::Primary,
            self.size[0],
            self.size[1],
            PixelFormat::Argb8888,
            self.size[0] as usize * 4,
            TargetOwnership::CpuVisible,
        );
        d.double_buffered = true;
        d.buffer_count = self.buffer_count() as u8;
        d.partial_refresh = true;
        d.vsync = VsyncSource::Display;
        d
    }

    fn frame_identity(&mut self) -> Result<Option<BufferIdentity>, DisplayError> {
        if self.failed {
            return Err(DisplayError::InvalidTarget);
        }
        Ok(Some(BufferIdentity {
            buffer: self.draw as u64 + 1,
            generation: 0,
        }))
    }

    fn acquire(&mut self, region: Rect) -> Result<Target<'_>, DisplayError> {
        if self.failed
            || region.width == 0
            || region.height == 0
            || region.x + region.width > self.size[0]
            || region.y + region.height > self.size[1]
        {
            return Err(DisplayError::InvalidTarget);
        }
        // The selected slot must remain separate from both scanout slots.
        if self.draw == self.front || self.queued == Some(self.draw) {
            return Err(DisplayError::InvalidTarget);
        }
        self.acquired = true;
        let slot = &mut self.slots[self.draw];
        let stride = slot.pitch;
        let offset = region.y as usize * stride + region.x as usize * 4;
        Ok(Target::CpuVisible(Surface::new(
            &mut slot.as_mut_slice()[offset..],
            region,
            stride,
            PixelFormat::Argb8888,
        )?))
    }

    fn flush(&mut self, regions: &[Rect]) -> Result<u64, DisplayError> {
        if self.failed || !self.acquired || regions.is_empty() {
            return Err(DisplayError::InvalidTarget);
        }
        self.slots[self.draw].flush_cache();
        if self.finish().is_err() {
            self.failed = true;
            return Err(DisplayError::Failed);
        }

        let fb = self.slots[self.draw].fb;
        if self
            .card
            .page_flip(self.old_crtc.handle(), fb, PageFlipFlags::EVENT, None)
            .is_err()
        {
            self.failed = true;
            return Err(DisplayError::Failed);
        }
        self.queued = Some(self.draw);
        self.acquired = false;
        self.sequence += 1;
        Ok(self.sequence)
    }

    fn wait(&mut self, token: u64) -> Result<(), DisplayError> {
        if self.failed || token != self.sequence {
            return Err(DisplayError::InvalidTarget);
        }
        drain_page_flips(
            &self.card,
            self.old_crtc.handle(),
            &mut self.front,
            &mut self.queued,
            false,
        )
        .map_err(|_| DisplayError::Failed)?;
        // Render into the free slot while the previous flip is pending.
        self.draw = self.pick_free_draw().ok_or(DisplayError::Failed)?;
        Ok(())
    }

    fn vsync(&mut self) -> VsyncSource {
        VsyncSource::Display
    }
}

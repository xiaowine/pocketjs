//! PocketJS rendering workloads inspired by the LVGL v9 benchmark demo.
extern crate alloc;
use alloc::borrow::Cow;
use microts::{
    runtime::{AotApp, AotGuest},
    Input, Ui,
};
use pocket_drivers::{
    DisplayOutput, FrameInput, InputClasses, RenderError, Renderer, RendererDescriptor,
};
use pocket_runtime::{GuestEnvironment, GuestFrame, Profile, Runtime, RuntimeConfig, RuntimeError};
use std::{
    error::Error,
    io,
    sync::atomic::{AtomicU64, Ordering},
    time::Instant,
};
#[cfg(feature = "kms")]
mod fast_drm;
#[cfg(not(feature = "kms"))]
mod preview;
include!("../gen/include.rs");
const PHYSICAL_SIZE: [u32; 2] = [1080, 1920];
const LOGICAL_SIZE: [u32; 2] = [540, 960];
const DENSITY: u32 = 2;
const PROFILE_HASH: [u8; 32] = *b"t153-mipi-1080p-2x-bench-aot-v18";

const SCENE_NAMES: [&str; 16] = [
    "Empty screen",
    "Moving wallpaper",
    "Single rectangle",
    "Multiple rectangles",
    "Multiple RGB images",
    "Multiple ARGB images",
    "Rotated ARGB images",
    "Multiple labels",
    "Screen sized text",
    "Multiple arcs",
    "Containers",
    "Containers with overlay",
    "Cards at 50%",
    "Cards at 50% (repeat)",
    "Containers with scrolling",
    "Widgets demo",
];

static LIST_HASH: AtomicU64 = AtomicU64::new(0);

static FRAME: AtomicU64 = AtomicU64::new(0);
static STAT_RASTER_NS: AtomicU64 = AtomicU64::new(0);
static FLUSHES: AtomicU64 = AtomicU64::new(0);
static DIRTY: AtomicU64 = AtomicU64::new(0);
struct TimedRenderer(pocket_raster::RasterRenderer);
impl Renderer for TimedRenderer {
    type Submission = ();
    fn descriptor(&self) -> RendererDescriptor {
        self.0.descriptor()
    }
    fn render(&mut self, frame: &mut FrameInput<'_>) -> Result<(), RenderError> {
        let t0 = Instant::now();
        let res = self.0.render(frame);
        STAT_RASTER_NS.fetch_add(t0.elapsed().as_nanos() as u64, Ordering::Relaxed);
        let hash = frame
            .list
            .words
            .iter()
            .fold(0x811c9dc5u32, |h, &v| (h ^ v).wrapping_mul(16777619));
        LIST_HASH.store(
            (frame.list.words.len() as u64) << 32 | hash as u64,
            Ordering::Relaxed,
        );
        res
    }
    fn wait(&mut self, sub: &()) -> Result<(), RenderError> {
        self.0.wait(sub)
    }
    fn retire(&mut self, sub: ()) {
        self.0.retire(sub)
    }
}

fn error(value: impl std::fmt::Debug) -> io::Error {
    io::Error::other(format!("{value:?}"))
}

fn props() -> generated::AppProps<'static> {
    let frame = FRAME.load(Ordering::Relaxed);
    let scene = (frame >> 32) as usize;
    generated::AppProps {
        scene: scene as i32,
        sceneName: SCENE_NAMES[scene],
        tick: frame as i32,
    }
}
struct Bench(generated::AppApp<'static, generated::AppModel>);
impl AotApp for Bench {
    fn mount(mut ui: Ui, env: &GuestEnvironment<'_>) -> Result<Self, RuntimeError> {
        assert_eq!(env.viewport, LOGICAL_SIZE);
        assert_eq!(env.tick_hz, TICK_HZ);
        assert!(ui.load_styles(include_bytes!("../gen/styles.bin")));
        load_fonts_in_place(&mut ui);
        load_images_in_place(&mut ui);
        Ok(Self(generated::AppApp::new(
            ui,
            props(),
            generated::AppModel::default(),
        )))
    }
    fn frame(&mut self, frame: &GuestFrame<'_>) -> Result<(), RuntimeError> {
        self.0.set_props(props());
        self.0.frame(&Input::buttons(frame.buttons));
        Ok(())
    }
}

struct Measured<D>(D);
impl<D: DisplayOutput> DisplayOutput for Measured<D> {
    type Token = D::Token;
    fn descriptor(&self) -> pocket_drivers::DisplayDescriptor {
        self.0.descriptor()
    }
    fn frame_identity(
        &mut self,
    ) -> Result<Option<pocket_drivers::BufferIdentity>, pocket_drivers::DisplayError> {
        self.0.frame_identity()
    }
    fn acquire(
        &mut self,
        rect: pocket_drivers::Rect,
    ) -> Result<pocket_drivers::Target<'_>, pocket_drivers::DisplayError> {
        self.0.acquire(rect)
    }
    fn flush(
        &mut self,
        regions: &[pocket_drivers::Rect],
    ) -> Result<Self::Token, pocket_drivers::DisplayError> {
        let token = self.0.flush(regions)?;
        FLUSHES.fetch_add(1, Ordering::Relaxed);
        DIRTY.fetch_add(
            regions
                .iter()
                .map(|r| u64::from(r.width) * u64::from(r.height))
                .sum(),
            Ordering::Relaxed,
        );
        Ok(token)
    }
    fn wait(&mut self, t: Self::Token) -> Result<(), pocket_drivers::DisplayError> {
        self.0.wait(t)
    }
    fn vsync(&mut self) -> pocket_drivers::VsyncSource {
        self.0.vsync()
    }
}
fn main() -> Result<(), Box<dyn Error>> {
    let profile = Profile {
        id: Cow::Borrowed("t153-mipi-1080p-2x"),
        cadences: Cow::Borrowed(&[TICK_HZ]),
        viewport: PHYSICAL_SIZE,
        logical_viewports: Cow::Borrowed(&[LOGICAL_SIZE]),
        dynamic_viewport: None,
        presentations: Cow::Borrowed(&[Cow::Borrowed("native")]),
        auxiliary: None,
        auxiliary_logical: Cow::Borrowed(&[]),
        density: DENSITY,
        animation: Cow::Borrowed("composited"),
        capabilities: Cow::Borrowed(&[
            Cow::Borrowed("input.buttons"),
            Cow::Borrowed("text.glyphs.baked"),
        ]),
        required_inputs: InputClasses::NONE,
    };

    let budget = (PHYSICAL_SIZE[0] as usize) * (PHYSICAL_SIZE[1] as usize) * 16;
    let mut runtime = Runtime::new(RuntimeConfig {
        profile_hash: PROFILE_HASH,
        host_abi: pocket_spec::BINDING_GENERATION,
        heap_limit: 32 * 1024 * 1024,
        frame_buffer_budget: budget,
        profile,
    })
    .map_err(error)?;

    let (guest, _app_state) = AotGuest::<Bench>::new();
    runtime.set_guest(Box::new(guest)).map_err(error)?;

    let renderer = runtime
        .add_renderer(TimedRenderer(
            pocket_raster::RasterRenderer::new(DENSITY).map_err(error)?,
        ))
        .map_err(error)?;

    #[cfg(feature = "kms")]
    let display = fast_drm::ZeroCopyDrmDisplay::open("/dev/dri/card0", PHYSICAL_SIZE)?;
    #[cfg(not(feature = "kms"))]
    let display = preview::Preview::new();
    runtime
        .add_display(Measured(display), renderer)
        .map_err(error)?;
    runtime
        .boot_aot_deferred(PROFILE_HASH, LOGICAL_SIZE, false, TICK_HZ)
        .map_err(error)?;
    runtime.present().map_err(error)?;
    let mut samples = Vec::with_capacity(SCENE_NAMES.len() * 24);
    for (id, &name) in SCENE_NAMES.iter().enumerate() {
        for tick in 1..=31 {
            FRAME.store(((id as u64) << 32) | tick, Ordering::Relaxed);
            let first = FLUSHES.load(Ordering::Relaxed) as usize;
            STAT_RASTER_NS.store(0, Ordering::Relaxed);
            LIST_HASH.store(0, Ordering::Relaxed);
            DIRTY.store(0, Ordering::Relaxed);
            let start = Instant::now();
            runtime.tick().map_err(error)?;
            let ns = start.elapsed().as_nanos();
            let last = FLUSHES.load(Ordering::Relaxed) as usize;
            if (7..=30).contains(&tick) {
                samples.push((
                    id,
                    name,
                    tick - 7,
                    first,
                    last,
                    ns,
                    STAT_RASTER_NS.load(Ordering::Relaxed),
                    DIRTY.load(Ordering::Relaxed),
                    LIST_HASH.load(Ordering::Relaxed),
                ));
            }
        }
    }
    runtime.shutdown().map_err(error)?;
    drop(runtime);
    #[cfg(feature = "kms")]
    let events = fast_drm::EVENTS.lock().unwrap();
    #[cfg(feature = "kms")]
    assert_eq!(events.len(), FLUSHES.load(Ordering::Relaxed) as usize);
    println!("scene,name,tick,tick_ns,raster_ns,dirty_px,list_hash,flushes,present_us");
    for (id, name, i, first, last, ns, raster, px, hash) in samples {
        #[cfg(feature = "kms")]
        let present = (events[last - 1].1 - events[first - 1].1).to_string();
        #[cfg(not(feature = "kms"))]
        let present = "";
        println!(
            "{id},{name},{i},{ns},{raster},{px},{hash:016x},{},{present}",
            last - first
        );
    }
    Ok(())
}

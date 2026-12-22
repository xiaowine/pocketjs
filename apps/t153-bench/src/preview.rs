//! CPU-only frame capture for reviewing the AOT scenes without a DRM device.
use super::{Ordering, FRAME, PHYSICAL_SIZE};
use pocket_drivers::{
    DisplayDescriptor, DisplayError, DisplayOutput, DisplayRole, PixelFormat, Rect, Surface,
    Target, TargetOwnership, VsyncSource,
};
const PITCH: usize = PHYSICAL_SIZE[0] as usize * 4;
pub struct Preview(Vec<u8>);
impl Preview {
    pub fn new() -> Self {
        Self(vec![0; PITCH * PHYSICAL_SIZE[1] as usize])
    }
}
impl DisplayOutput for Preview {
    type Token = ();
    fn descriptor(&self) -> DisplayDescriptor {
        DisplayDescriptor::new(
            DisplayRole::Primary,
            PHYSICAL_SIZE[0],
            PHYSICAL_SIZE[1],
            PixelFormat::Argb8888,
            PITCH,
            TargetOwnership::CpuVisible,
        )
    }
    fn acquire(&mut self, rect: Rect) -> Result<Target<'_>, DisplayError> {
        let offset = rect.y as usize * PITCH + rect.x as usize * 4;
        Ok(Target::CpuVisible(Surface::new(
            &mut self.0[offset..],
            rect,
            PITCH,
            PixelFormat::Argb8888,
        )?))
    }
    fn flush(&mut self, _: &[Rect]) -> Result<(), DisplayError> {
        let frame = FRAME.load(Ordering::Relaxed);
        if frame as u32 == 31 {
            let scene = frame >> 32;
            std::fs::write(format!("scene-{scene:02}.bgra"), &self.0)
                .map_err(|_| DisplayError::Failed)?;
        }
        Ok(())
    }
    fn wait(&mut self, _: ()) -> Result<(), DisplayError> {
        Ok(())
    }
    fn vsync(&mut self) -> VsyncSource {
        VsyncSource::None
    }
}

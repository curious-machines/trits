use processor::Memory;
use trit_core::Word;

use crate::color;

/// Memory-mapped I/O register addresses for display control.
pub const FB_BASE_ADDR: i64 = 65500;
pub const FB_WIDTH_ADDR: i64 = 65501;
pub const FB_HEIGHT_ADDR: i64 = 65502;
pub const FB_ENABLE_ADDR: i64 = 65503;

/// Default display dimensions.
pub const DEFAULT_WIDTH: u32 = 243;
pub const DEFAULT_HEIGHT: u32 = 243;

/// Display state extracted from memory-mapped registers.
pub struct DisplayState {
    pub enabled: bool,
    pub fb_base: i64,
    pub width: u32,
    pub height: u32,
}

impl DisplayState {
    /// Read display configuration from memory-mapped I/O registers.
    pub fn from_memory(memory: &Memory) -> Self {
        let fb_base = memory
            .read(Word::from_i64(FB_BASE_ADDR))
            .map(|w| w.to_i64())
            .unwrap_or(0);
        let width = memory
            .read(Word::from_i64(FB_WIDTH_ADDR))
            .map(|w| w.to_i64().max(0) as u32)
            .unwrap_or(0);
        let height = memory
            .read(Word::from_i64(FB_HEIGHT_ADDR))
            .map(|w| w.to_i64().max(0) as u32)
            .unwrap_or(0);
        let enable_val = memory
            .read(Word::from_i64(FB_ENABLE_ADDR))
            .map(|w| w.to_i64())
            .unwrap_or(0);

        DisplayState {
            enabled: enable_val > 0,
            fb_base,
            width: if width == 0 { DEFAULT_WIDTH } else { width },
            height: if height == 0 { DEFAULT_HEIGHT } else { height },
        }
    }

    /// Render the framebuffer to an RGBA pixel buffer.
    /// Returns a Vec<u8> of length width * height * 4 (RGBA).
    pub fn render_to_rgba(&self, memory: &Memory) -> Vec<u8> {
        let pixel_count = (self.width as usize) * (self.height as usize);
        let mut rgba = vec![0u8; pixel_count * 4];

        for i in 0..pixel_count {
            let addr = self.fb_base + i as i64;
            let word = memory.read(Word::from_i64(addr)).unwrap_or(Word::ZERO);
            let [r, g, b, _a] = color::pixel_to_rgba(word);
            let offset = i * 4;
            rgba[offset] = r;
            rgba[offset + 1] = g;
            rgba[offset + 2] = b;
            rgba[offset + 3] = 255; // Always fully opaque
        }

        rgba
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::rgba_to_pixel;

    #[test]
    fn test_from_memory_defaults() {
        let mem = Memory::new(65536);
        let state = DisplayState::from_memory(&mem);
        // All registers are zero, so display is disabled with default dimensions.
        assert!(!state.enabled);
        assert_eq!(state.fb_base, 0);
        assert_eq!(state.width, DEFAULT_WIDTH);
        assert_eq!(state.height, DEFAULT_HEIGHT);
    }

    #[test]
    fn test_from_memory_configured() {
        let mut mem = Memory::new(65536);
        mem.write(Word::from_i64(FB_BASE_ADDR), Word::from_i64(10000))
            .unwrap();
        mem.write(Word::from_i64(FB_WIDTH_ADDR), Word::from_i64(16))
            .unwrap();
        mem.write(Word::from_i64(FB_HEIGHT_ADDR), Word::from_i64(16))
            .unwrap();
        mem.write(Word::from_i64(FB_ENABLE_ADDR), Word::from_i64(1))
            .unwrap();

        let state = DisplayState::from_memory(&mem);
        assert!(state.enabled);
        assert_eq!(state.fb_base, 10000);
        assert_eq!(state.width, 16);
        assert_eq!(state.height, 16);
    }

    #[test]
    fn test_render_small_framebuffer() {
        let mut mem = Memory::new(65536);
        // Set up a 2x2 display at base address 1000.
        mem.write(Word::from_i64(FB_BASE_ADDR), Word::from_i64(1000))
            .unwrap();
        mem.write(Word::from_i64(FB_WIDTH_ADDR), Word::from_i64(2))
            .unwrap();
        mem.write(Word::from_i64(FB_HEIGHT_ADDR), Word::from_i64(2))
            .unwrap();
        mem.write(Word::from_i64(FB_ENABLE_ADDR), Word::from_i64(1))
            .unwrap();

        // Write a white pixel (255, 255, 255, 255) at position 0.
        let white = rgba_to_pixel(255, 255, 255, 255);
        mem.write(Word::from_i64(1000), white).unwrap();

        // Write a black pixel (0, 0, 0, 0) at position 1.
        let black = rgba_to_pixel(0, 0, 0, 0);
        mem.write(Word::from_i64(1001), black).unwrap();

        // Positions 2 and 3 are zero (Word::ZERO) -> mid-gray (127, 127, 127, 127).

        let state = DisplayState::from_memory(&mem);
        let rgba = state.render_to_rgba(&mem);

        assert_eq!(rgba.len(), 2 * 2 * 4);

        // Pixel 0: white (alpha forced to 255)
        assert_eq!(rgba[0], 255);
        assert_eq!(rgba[1], 255);
        assert_eq!(rgba[2], 255);
        assert_eq!(rgba[3], 255);

        // Pixel 1: black RGB, alpha forced to 255
        assert!(rgba[4] <= 1);
        assert!(rgba[5] <= 1);
        assert!(rgba[6] <= 1);
        assert_eq!(rgba[7], 255);

        // Pixel 2: mid-gray RGB (zero word), alpha forced to 255
        assert_eq!(rgba[8], 127);
        assert_eq!(rgba[9], 127);
        assert_eq!(rgba[10], 127);
        assert_eq!(rgba[11], 255);
    }
}

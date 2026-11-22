#![no_std]

extern crate alloc;

use alloc::ffi::CString;
use forge::fs::romfs;
use forge::log::prelude::*;
use forge::mt::fs::{MtFile, OpenMode};
use forge::patch::Patch;

// Main module offset in GU 1.4.0. Angle units are 1/65536 of a turn.
const ANGLE_TABLE: u32 = 0x0162_B60C;
const ORIGINAL: [u16; 5] = [0, 1456, 2367, 1456, 1820];
const DEFAULT_PERCENT: u32 = 50;
const ORIGINAL_PERCENT: u32 = 100;

fn parse_percent(text: &str) -> Option<u32> {
    for line in text.trim_start_matches('\u{feff}').lines() {
        let line = line.split([';', '#']).next().unwrap_or("");
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key.trim() == "spread_percent" {
            return value.trim().parse().ok().filter(|&percent| percent <= 200);
        }
    }
    None
}

fn load_percent() -> u32 {
    let path = CString::new(alloc::format!(
        "{}:/nativeNX/plugins/bow_spread.ini",
        romfs::mount_point()
    ))
    .expect("valid ROMFS path");
    let Ok(file) = MtFile::open(&path, OpenMode::Read) else {
        warn!("bow_spread: missing INI, using {}%", DEFAULT_PERCENT);
        return DEFAULT_PERCENT;
    };
    let mut buffer = [0u8; 1024];
    let count = file.read(&mut buffer);
    file.close();
    let percent = core::str::from_utf8(&buffer[..count])
        .ok()
        .and_then(parse_percent);
    percent.unwrap_or_else(|| {
        warn!("bow_spread: invalid spread_percent; keeping original width");
        ORIGINAL_PERCENT
    })
}

#[forge::entry]
fn main() {
    let percent = load_percent();
    if percent == ORIGINAL_PERCENT {
        info!("bow_spread: original width (100%)");
        return;
    }

    let address = forge::mem::text_addr() + ANGLE_TABLE;
    let current = unsafe { core::ptr::read_volatile(address as *const [u16; 5]) };
    if current != ORIGINAL {
        warn!("bow_spread: unexpected angle table; leaving data untouched");
        return;
    }

    // The original scatter selector (6..=10) indexes these four steps.
    // Other shots use entry zero, which stays zero.
    let scaled = ORIGINAL.map(|angle| ((u32::from(angle) * percent + 50) / 100) as u16);
    let bytes = scaled.map(u16::to_le_bytes);
    let patch = Patch::new(address + 2, &bytes.as_flattened()[2..], true);
    if !patch.enabled() {
        warn!("bow_spread: could not apply angle table");
        return;
    }

    // Forge restores a dropped patch. Keep this startup setting until game exit.
    core::mem::forget(patch);
    info!("bow_spread: spread={}%, steps={:?}", percent, scaled);
}

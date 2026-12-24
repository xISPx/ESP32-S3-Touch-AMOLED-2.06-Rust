//! OTA slot selector helpers (otadata partition at 0xd000, 2 x 4 KiB sectors).
//!
//! `esp_ota_select_entry_t` layout (32 bytes, 8 words):
//!   word 0: ota_seq (1 = ota_0, 2 = ota_1)
//!   words 1..=5: seq_label[20] (zeros)
//!   word 6: ota_state (2 = ESP_OTA_IMG_VALID)
//!   word 7: crc32 over the 4 little-endian bytes of ota_seq only
//! CRC algorithm: reflected CRC-32, raw init 0, final XOR 0xFFFFFFFF
//! (`esp_rom_crc32_le(0xFFFFFFFF, &ota_seq, 4)`).

use esp_hal::Blocking;
use esp_hal::flash::Flash;

pub const OTADATA_START: u32 = 0xd000;
pub const OTADATA_END: u32 = 0xf000;

fn ota_crc(seq: u32) -> u32 {
    let mut crc = 0u32;
    for b in seq.to_le_bytes() {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if (crc & 1) != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    crc ^ 0xFFFF_FFFF
}

/// Make `ota_0` (slot 0) or `ota_1` (slot 1) the active boot slot.
/// Erases both otadata sectors first, then writes a valid entry into sector 0.
pub fn set_boot_slot(
    flash: &mut Flash<'_, Blocking>,
    slot: u8,
) -> Result<(), esp_hal::flash::Error> {
    let seq = (slot as u32) + 1;
    let crc = ota_crc(seq);
    let mut entry = [0u32; 8];
    entry[0] = seq;
    // entry[1..=5] stay zero (seq_label)
    entry[6] = 2; // ESP_OTA_IMG_VALID
    entry[7] = crc;

    // Erase both copies of otadata.
    unsafe {
        flash.erase(OTADATA_START, OTADATA_END)?;
    }
    unsafe {
        flash.write(OTADATA_START, &entry)?;
    }
    Ok(())
}

/// Invalidate otadata so the bootloader falls back to the factory (WATCH) partition.
pub fn clear_boot_slot(flash: &mut Flash<'_, Blocking>) -> Result<(), esp_hal::flash::Error> {
    unsafe {
        flash.erase(OTADATA_START, OTADATA_END)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_seq1_matches_hardware() {
        assert_eq!(ota_crc(1), 0x4743_989A);
    }
}

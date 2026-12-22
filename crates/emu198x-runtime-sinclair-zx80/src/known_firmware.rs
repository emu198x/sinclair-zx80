//! The published dumps of the ZX80 firmware, by chip, size and SHA-1.
//!
//! The names and checksums are those of MAME's ROM set `zx80`. `emu198x-shell`
//! finds a chip by them whatever its file is called, on its own or in a set's
//! zip.

use emu198x_shell::{DumpPart, KnownFirmware};

use crate::profiles::{Model, ROM_FIRMWARE_ID};

const KNOWN: &[KnownFirmware] = &[KnownFirmware::new(
    ROM_FIRMWARE_ID,
    &[DumpPart::whole(
        "zx80.rom",
        0x1000,
        "b6769a3197c77009e0933e038c15b43cf4c98c7a",
    )],
)];

pub(crate) const fn known_firmware(model: Model) -> &'static [KnownFirmware] {
    match model {
        Model::Zx80 | Model::Zx80Usa | Model::Zx80RamPack => KNOWN,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_dump_is_for_an_image_its_model_takes() {
        for model in Model::ALL {
            let sources = model.firmware_sources();
            for entry in known_firmware(model) {
                assert!(
                    sources.iter().any(|source| source.id == entry.id),
                    "{model:?}: {}",
                    entry.id
                );
                assert_eq!(entry.image_size(), 0x1000, "{model:?}: {}", entry.id);
                for part in entry.parts {
                    assert!(part.offset + part.length <= part.size, "{}", part.chip);
                    assert_eq!(part.sha1.len(), 40, "{}", part.chip);
                }
            }
        }
    }
}

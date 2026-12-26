//! Image loading shared by the `fw_values_*` tests (`NS4_LLE_DIR`, OS v1.66).

use nord_lle::arm::Arm0;

pub fn read(file: &str) -> Option<Vec<u8>> {
    let Some(dir) = std::env::var_os("NS4_LLE_DIR") else {
        eprintln!("SKIPPED: NS4_LLE_DIR not set");
        return None;
    };
    let path = std::path::Path::new(&dir).join(file);
    Some(std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display())))
}

pub fn boot() -> Option<Arm0> {
    let (code, sram) = (read("arm/bank0_CODE.bin")?, read("arm/bank0_SRAM.bin")?);
    let ee = read("arm/eeprom.bin")?;
    Some(Arm0::boot(&code, &sram, Some(&ee)).expect("boot"))
}

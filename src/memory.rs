use sysinfo::{MemoryRefreshKind, RefreshKind, System};
pub struct MemoryInfo {
    pub total_ram: f64,
    pub available_ram: f64,
    pub used_ram: f64,
    pub total_swap: f64,
    pub used_swap: f64,
}

pub fn get_memory_info() -> Result<MemoryInfo, sysinfo::Error> {
    let system = System::new_with_specifics(
        RefreshKind::nothing().with_memory(MemoryRefreshKind::everything()),
    )?;
    Ok(MemoryInfo {
        total_ram: bytes_to_gb(system.total_memory()),
        available_ram: bytes_to_gb(system.available_memory()),
        used_ram: bytes_to_gb(system.used_memory()),
        total_swap: bytes_to_gb(system.total_swap()),
        used_swap: bytes_to_gb(system.used_swap()),
    })
}
pub fn bytes_to_gb(bytes: u64) -> f64 {
    let gb = bytes as f64 / 1024.0_f64.powi(3);
    (gb * 100.0).round() / 100.0
}

use sysinfo::{CpuRefreshKind, RefreshKind, System};

pub struct CpuInfo {
    pub brand: String,
    pub logical_cores: usize,
}

pub fn get_cpu_info() -> Result<CpuInfo, sysinfo::Error> {
    //Creating System instance
    //telling sysinfo to collect CPU information rather then request every category of system inforamtion
    // - RefreshKind::nothing() starts with no categories selected.
    // - .with_cpu(...) enables CPU information collection.
    // - CpuRefreshKind::everything() requests the available CPU information.
    // ? That means it can either return:
    // - Ok(System) when initialization succeeds.
    // - Err(error) when initialization fails.
    // The ? operator propagates the error to our calling function instead of forcing us to handle it immediately.
    let system =
        System::new_with_specifics(RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()))?;
    let cpus = system.cpus();
    let brand = cpus
        .first()
        .map(|cpu| cpu.brand().to_owned())
        .unwrap_or_else(|| "Unknown".to_string());
    let logical_cores = cpus.len();

    Ok(CpuInfo {
        brand,
        logical_cores,
    })
}

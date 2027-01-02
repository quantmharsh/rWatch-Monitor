use sysinfo::{ProcessRefreshKind, RefreshKind, System};
pub struct ProcessInfo {
    pub pid: String,
    pub name: String,
}
pub fn get_process_info() -> Result<Vec<ProcessInfo>, sysinfo::Error> {
    let system = System::new_with_specifics(
        RefreshKind::nothing().with_processes(ProcessRefreshKind::everything()),
    )?;
    let processes = system
        .processes()
        .iter()
        .map(|(pid, process)| ProcessInfo {
            pid: pid.to_string(),
            name: process.name().to_string_lossy().into_owned(),
        })
        .collect();
    Ok(processes)
}

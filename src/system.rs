use ::std::env::consts::{ARCH, OS};

pub struct SystemInfo {
    pub operating_system: &'static str,
    pub architecture: &'static str,
}
pub fn get_system_info() -> SystemInfo {
    SystemInfo {
        operating_system: OS,
        architecture: ARCH,
    }
}

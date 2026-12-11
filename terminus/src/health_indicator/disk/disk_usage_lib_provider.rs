use std::path::Path;

use sysinfo::{Disks, System};

pub const DiskUsageLibProvider: &str = "DiskUsageLibProvider";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiskSpace {
    pub free: u64,
    pub size: u64,
}

pub trait CheckDiskSpace: Send + Sync {
    fn check_disk_space(&self, path: &str) -> Result<DiskSpace, String>;
}

#[derive(Default)]
pub struct SysinfoDiskSpace;

impl CheckDiskSpace for SysinfoDiskSpace {
    fn check_disk_space(&self, path: &str) -> Result<DiskSpace, String> {
        let _system = System::new();
        let disks = Disks::new_with_refreshed_list();
        let target = Path::new(path);
        let disk = disks
            .iter()
            .filter(|disk| target.starts_with(disk.mount_point()))
            .max_by_key(|disk| disk.mount_point().as_os_str().len())
            .or_else(|| disks.iter().next())
            .ok_or_else(|| "No disk information available".to_string())?;

        Ok(DiskSpace {
            free: disk.available_space(),
            size: disk.total_space(),
        })
    }
}

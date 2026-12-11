//! Lightweight Linux container and virtualization detection.
//! Uses only native `/proc`, `/sys/class/dmi/id`, marker files, and env vars.
use super::util::read_dmi;
use std::{env, fs, path::Path};

fn classify_cgroup(content: &str) -> Option<&'static str> {
    let lower = content.to_ascii_lowercase();
    if lower.contains("kubepods") {
        Some("Container (Kubernetes)")
    } else if lower.contains("docker") {
        Some("Container (Docker)")
    } else if lower.contains("libpod") || lower.contains("podman") {
        Some("Container (Podman)")
    } else if lower.contains("lxc") {
        Some("Container (LXC)")
    } else if lower.contains("containerd") {
        Some("Container (containerd)")
    } else {
        None
    }
}

fn classify_container_env(value: &str) -> Option<&'static str> {
    match value.trim().to_ascii_lowercase().as_str() {
        "" => None,
        "docker" => Some("Container (Docker)"),
        "podman" | "oci" => Some("Container (Podman)"),
        "lxc" | "lxc-libvirt" => Some("Container (LXC)"),
        "systemd-nspawn" => Some("Container (systemd-nspawn)"),
        _ => Some("Container"),
    }
}

fn classify_dmi(text: &str) -> Option<&'static str> {
    let lower = text.to_ascii_lowercase();
    if lower.contains("vmware") {
        Some("VM (VMware)")
    } else if lower.contains("virtualbox") || lower.contains("innotek") || lower.contains("oracle")
    {
        Some("VM (VirtualBox)")
    } else if lower.contains("qemu") || lower.contains("kvm") || lower.contains("bochs") {
        Some("VM (KVM/QEMU)")
    } else if lower.contains("microsoft corporation") && lower.contains("virtual")
        || lower.contains("hyper-v")
    {
        Some("VM (Hyper-V)")
    } else if lower.contains("xen") {
        Some("VM (Xen)")
    } else if lower.contains("parallels") {
        Some("VM (Parallels)")
    } else if lower.contains("bhyve") {
        Some("VM (bhyve)")
    } else if lower.contains("amazon ec2") || lower.contains("google compute engine") {
        Some("VM (Cloud)")
    } else {
        None
    }
}

fn is_wsl(osrelease: &str) -> bool {
    let lower = osrelease.to_ascii_lowercase();
    lower.contains("microsoft") || lower.contains("wsl")
}

fn has_hypervisor_flag(cpuinfo: &str) -> bool {
    cpuinfo.lines().any(|line| {
        let Some((key, value)) = line.split_once(':') else {
            return false;
        };
        key.trim() == "flags" && value.split_whitespace().any(|flag| flag == "hypervisor")
    })
}

pub fn environment() -> String {
    if Path::new("/run/.containerenv").exists() {
        return "Container (Podman)".into();
    }
    if Path::new("/.dockerenv").exists() {
        return "Container (Docker)".into();
    }
    if let Ok(value) = env::var("container")
        && let Some(kind) = classify_container_env(&value)
    {
        return kind.into();
    }
    if let Ok(cgroup) = fs::read_to_string("/proc/1/cgroup")
        && let Some(kind) = classify_cgroup(&cgroup)
    {
        return kind.into();
    }
    if let Ok(osrelease) = fs::read_to_string("/proc/sys/kernel/osrelease")
        && is_wsl(&osrelease)
    {
        return "WSL".into();
    }
    for field in ["product_name", "sys_vendor", "bios_vendor", "board_vendor"] {
        if let Some(value) = read_dmi(field)
            && let Some(kind) = classify_dmi(&value)
        {
            return kind.into();
        }
    }
    if let Ok(cpuinfo) = fs::read_to_string("/proc/cpuinfo")
        && has_hypervisor_flag(&cpuinfo)
    {
        return "VM".into();
    }
    "Bare Metal".into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_containers_from_cgroup_and_env() {
        assert_eq!(
            classify_cgroup("0::/system.slice/docker-1234.scope"),
            Some("Container (Docker)")
        );
        assert_eq!(
            classify_cgroup("0::/kubepods.slice/kubepods-burstable.slice"),
            Some("Container (Kubernetes)")
        );
        assert_eq!(classify_cgroup("0::/init.scope"), None);
        assert_eq!(classify_container_env("podman"), Some("Container (Podman)"));
        assert_eq!(classify_container_env("lxc"), Some("Container (LXC)"));
        assert_eq!(classify_container_env(""), None);
    }

    #[test]
    fn classifies_vms_and_wsl() {
        assert_eq!(
            classify_dmi("Standard PC (Q35 + ICH9, 2009) QEMU"),
            Some("VM (KVM/QEMU)")
        );
        assert_eq!(classify_dmi("VMware Virtual Platform"), Some("VM (VMware)"));
        assert_eq!(classify_dmi("VirtualBox"), Some("VM (VirtualBox)"));
        assert_eq!(classify_dmi("Latitude 3320"), None);
        assert!(is_wsl("6.6.36.3-microsoft-standard-WSL2"));
        assert!(!is_wsl("7.0.0-48-generic"));
    }

    #[test]
    fn detects_cpuinfo_hypervisor_flag() {
        assert!(has_hypervisor_flag("flags\t\t: fpu vme hypervisor sse\n"));
        assert!(!has_hypervisor_flag("flags\t\t: fpu vme sse\n"));
    }
}

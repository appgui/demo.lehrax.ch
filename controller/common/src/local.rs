//! Reading the machine this demo runs on.

#[cfg(not(target_os = "android"))]
use sysinfo::Components;
use sysinfo::{MemoryRefreshKind, RefreshKind, System};

use crate::state::NO_VALUE;

/// The free memory of this machine, with what sysinfo has already read.
///
/// Memory is the only kind kept here: the demo shows nothing else, and reading the rest is dear.
pub struct Memory {
  sys: System,
}

impl Memory {
  pub fn new() -> Self {
    Self {
      sys: System::new_with_specifics(
        RefreshKind::nothing().with_memory(MemoryRefreshKind::everything()),
      ),
    }
  }

  /// How much memory is free right now, in bytes.
  pub fn free_bytes(&mut self) -> u64 {
    self.sys.refresh_memory();
    self.sys.available_memory()
  }
}

impl Default for Memory {
  fn default() -> Self {
    Self::new()
  }
}

/// How long this machine has been up, as `dd:hh:mm:ss`.
pub fn uptime() -> String {
  format_uptime(System::uptime())
}

/// How warm the CPU is, with one decimal, or [`NO_VALUE`] where the machine does not say.
pub fn temperature() -> String {
  #[cfg(target_os = "android")]
  {
    thermal_zone()
  }
  // sysinfo does not enumerate the hwmon sensors of a phone, so Android reads the kernel itself.
  #[cfg(not(target_os = "android"))]
  {
    Components::new_with_refreshed_list()
      .iter()
      .find(|component| {
        let label = component.label().to_lowercase();
        label.contains("tctl")
          || label.contains("package id 0")
          || label.starts_with("core 0")
          || label.contains("cpu temp")
      })
      .and_then(|component| component.temperature())
      .map(|celsius| format!("{celsius:.1}°C"))
      .unwrap_or_else(|| NO_VALUE.to_owned())
  }
}

/// The first zone that sounds like the CPU or the whole chip and gives a sane temperature.
#[cfg(target_os = "android")]
fn thermal_zone() -> String {
  for zone in 0u8..=30 {
    let type_path = format!("/sys/class/thermal/thermal_zone{zone}/type");
    let Ok(kind) = std::fs::read_to_string(&type_path) else {
      continue;
    };
    let kind = kind.trim().to_lowercase();
    if !kind.contains("cpu") && !kind.contains("soc") && kind != "skin" {
      continue;
    }
    let temp_path = format!("/sys/class/thermal/thermal_zone{zone}/temp");
    let Ok(raw) = std::fs::read_to_string(&temp_path) else {
      continue;
    };
    let Ok(milli) = raw.trim().parse::<f32>() else {
      continue;
    };
    let celsius = milli / 1000.0;
    if (1.0..150.0).contains(&celsius) {
      return format!("{celsius:.1}°C");
    }
  }
  NO_VALUE.to_owned()
}

/// Bytes the way the window shows them: `12GB 340MB`, or `340MB` below a gigabyte.
pub fn memory_text(bytes: u64) -> String {
  let giga = bytes / 1_073_741_824;
  let mega = (bytes % 1_073_741_824) / 1_048_576;
  match giga {
    0 => format!("{mega}MB"),
    _ => format!("{giga}GB {mega}MB"),
  }
}

/// Seconds as `dd:hh:mm:ss`, the way the window shows an uptime.
pub fn format_uptime(seconds: u64) -> String {
  let days = seconds / 86_400;
  let hours = (seconds % 86_400) / 3_600;
  let minutes = (seconds % 3_600) / 60;
  let seconds = seconds % 60;
  format!("{days:02}:{hours:02}:{minutes:02}:{seconds:02}")
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn an_uptime_is_written_the_way_the_window_shows_it() {
    assert_eq!(format_uptime(0), "00:00:00:00");
    assert_eq!(format_uptime(59), "00:00:00:59");
    assert_eq!(format_uptime(60), "00:00:01:00");
    assert_eq!(format_uptime(3_600), "00:01:00:00");
    assert_eq!(format_uptime(90_061), "01:01:01:01");
    assert_eq!(format_uptime(86_400 + 3_661), "01:01:01:01");
  }

  #[test]
  fn memory_is_written_the_way_the_window_shows_it() {
    assert_eq!(memory_text(0), "0MB");
    assert_eq!(memory_text(512 * 1_048_576), "512MB");
    assert_eq!(memory_text(1_073_741_824 + 340 * 1_048_576), "1GB 340MB");
  }
}

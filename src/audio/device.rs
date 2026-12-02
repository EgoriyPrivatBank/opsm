//! Output device discovery and opening.

use rodio::MixerDeviceSink;
use rodio::cpal::traits::{DeviceTrait, HostTrait};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputDevice {
    pub name: String,
    pub is_default: bool,
}

/// Opens the system default output. The returned sink must stay alive.
pub fn open_default() -> Result<MixerDeviceSink, String> {
    rodio::DeviceSinkBuilder::open_default_sink().map_err(|error| error.to_string())
}

pub fn list() -> Result<Vec<OutputDevice>, String> {
    let host = rodio::cpal::default_host();
    let default_id = host.default_output_device().map(|device| device.id());

    let devices = host.output_devices().map_err(|error| error.to_string())?;
    let mut result = Vec::new();

    for device in devices {
        let name = device
            .description()
            .map(|description| description.name().to_owned())
            .unwrap_or_else(|_| device.to_string());

        result.push(OutputDevice {
            is_default: Some(device.id()) == default_id,
            name,
        });
    }

    Ok(result)
}

#![expect(
    clippy::unnecessary_wraps,
    reason = "The point of the wraps is to keep a consistent interface between xorg and wayland implementations"
)]

use cairo::{Format as CairoImageFormat, ImageSurface};
use kcshot_data::settings::Settings;
use libwayshot::WayshotConnection;

use crate::DisplayServerKind;
use crate::{Result, Window, WmFeatures};

mod hyprland;
mod niri;

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("Failed to deserialize output of '{command}': {error}")]
    Deserialize {
        error: serde_json::Error,
        command: String,
    },
    #[error("Failed to take screenshot: {0}")]
    Wayshot(#[from] libwayshot::Error),
    #[error("Failed to retrive windows: {details}")]
    FailedToRetrieveWindows {
        #[source]
        details: Box<dyn std::error::Error>,
    },
}

pub(super) fn get_wm_features() -> Result<WmFeatures> {
    let xdg_current_desktop = std::env::var("XDG_CURRENT_DESKTOP");

    let display_server_kind = match xdg_current_desktop {
        Ok(xdg_current_desktop) => {
            if xdg_current_desktop.eq_ignore_ascii_case("hyprland") {
                DisplayServerKind::Hyprland
            } else if xdg_current_desktop.eq_ignore_ascii_case("niri") {
                DisplayServerKind::Niri {
                    can_retrieve_windows: niri::can_retrieve_windows(),
                }
            } else {
                tracing::warn!(
                    "Unknown Wayland compositor ('{xdg_current_desktop}'), assuming a generic Wayland setup."
                );
                DisplayServerKind::GenericWayland
            }
        }
        Err(why) => {
            tracing::warn!(
                "Failed to retrieve $XDG_CURRENT_DESKTOP, assuming a generic Wayland setup: {why}"
            );
            DisplayServerKind::GenericWayland
        }
    };

    let wm_features = WmFeatures {
        display_server_kind,
        screenshot_method: match display_server_kind {
            DisplayServerKind::Niri { .. } | DisplayServerKind::Hyprland => {
                crate::ScreenshotMethod::WlrScreencopy
            }
            _ => crate::ScreenshotMethod::Portals,
        },
    };

    Ok(wm_features)
}

pub(super) fn take_screenshot() -> Result<ImageSurface> {
    let wayshot_connection = WayshotConnection::new().map_err(Error::Wayshot)?;
    let image_buffer = wayshot_connection
        .screenshot_all(Settings::open().capture_mouse_cursor())
        .map_err(Error::Wayshot)?;

    let width = image_buffer.width();
    let height = image_buffer.height();
    let stride = CairoImageFormat::Rgb24.stride_for_width(width)?;

    let screenshot = ImageSurface::create_for_data(
        image_buffer
            .into_rgba8()
            .into_vec()
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|c| [c[2], c[1], c[0], c[3]])
            .collect::<Vec<_>>(),
        CairoImageFormat::Rgb24,
        width as i32,
        height as i32,
        stride,
    )?;

    Ok(screenshot)
}

pub(super) fn get_windows() -> Result<Vec<Window>> {
    let wm_features = WmFeatures::get()?;

    match wm_features.display_server_kind {
        DisplayServerKind::Hyprland => hyprland::get_windows(),
        DisplayServerKind::Niri {
            can_retrieve_windows: true,
        } => niri::get_windows(),
        _ => Ok(vec![]),
    }
}

use kcshot_data::geometry::Rectangle;

use super::Error;
use crate::{Result, Window};

pub fn get_windows() -> Result<Vec<Window>> {
    use serde::{Deserialize, de::DeserializeOwned};

    #[derive(Deserialize)]
    struct HyprWindow {
        at: [f64; 2],
        size: [f64; 2],
        workspace: HyprWorkspace,
        monitor: i32,
    }

    #[derive(Deserialize)]
    struct HyprWorkspace {
        id: i32,
    }

    #[derive(Deserialize)]
    struct HyprBorderSize {
        int: i32,
    }

    fn spawn_and_parse_output<O: DeserializeOwned>(command_str: &str) -> Result<O> {
        let mut argv = command_str.split_ascii_whitespace();
        let mut command = std::process::Command::new(argv.next().unwrap());

        for arg in argv {
            command.arg(arg);
        }

        let output = command.output()?;

        Ok(
            serde_json::from_slice(&output.stdout).map_err(|error| Error::Deserialize {
                error,
                command: command_str.into(),
            })?,
        )
    }

    let border_size =
        spawn_and_parse_output::<HyprBorderSize>("hyprctl -j getoption general:border_size")?.int
            as f64;
    let active_window = spawn_and_parse_output::<HyprWindow>("hyprctl -j activewindow")?;
    let hypr_windows: Vec<_> = spawn_and_parse_output::<Vec<HyprWindow>>("hyprctl -j clients")?
        .into_iter()
        .filter(|win| {
            win.workspace.id == active_window.workspace.id && win.monitor == active_window.monitor
        })
        .collect();

    let mut windows = Vec::with_capacity(hypr_windows.len());

    for window in hypr_windows {
        let outer_rect = Rectangle {
            x: window.at[0] - border_size,
            y: window.at[1] - border_size,
            w: window.size[0] + 2.0 * border_size,
            h: window.size[1] + 2.0 * border_size,
        };

        let content_rect = Rectangle {
            x: window.at[0],
            y: window.at[1],
            w: window.size[0],
            h: window.size[1],
        };

        windows.push(Window {
            outer_rect,
            content_rect,
        });
    }

    Ok(windows)
}

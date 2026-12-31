use std::{error::Error as StdError, fmt::Display, io};

use super::Error;
use crate::{Result, Window};

use kcshot_data::geometry::Rectangle;
use niri_ipc::{Reply, Request, Response, socket::Socket};

#[derive(Debug)]
pub(super) struct NiriError {
    io_error: Option<io::Error>,
    ipc_error: Option<String>,
}

impl Display for NiriError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(io) = &self.io_error {
            f.write_str("io error when writing to niri socket ")?;
            f.write_fmt(format_args!("{io}"))?;
        }

        if let Some(ipc) = &self.ipc_error {
            f.write_str("niri returned an error processing the request ")?;
            f.write_fmt(format_args!("{ipc}"))?;
        }

        Ok(())
    }
}

impl StdError for NiriError {}

trait FlattenError {
    fn flatten(self) -> Result<Response>;
}

impl FlattenError for io::Result<Reply> {
    fn flatten(self) -> Result<Response> {
        match self {
            Ok(reply) => match reply {
                Ok(resp) => Ok(resp),
                Err(err) => Err(Error::FailedToRetrieveWindows {
                    details: Box::new(NiriError {
                        io_error: None,
                        ipc_error: Some(err),
                    }),
                }
                .into()),
            },
            Err(err) => Err(Error::FailedToRetrieveWindows {
                details: Box::new(NiriError {
                    io_error: Some(err),
                    ipc_error: None,
                }),
            }
            .into()),
        }
    }
}

pub fn can_retrieve_windows() -> bool {
    let mut socket = match Socket::connect() {
        Ok(s) => s,
        Err(why) => {
            tracing::warn!(
                "Failed to connect to niri socket, window geometry detection won't run: {why:?}"
            );

            return false;
        }
    };

    let reply = match socket.send(Request::Version).flatten() {
        Ok(r) => r,
        Err(why) => {
            tracing::info!(
                "Failed to get niri version information, returning false from can_retrieve_windows: {why}"
            );
            return false;
        }
    };

    if let Response::Version(version) = reply {
        tracing::info!("Running on niri {version}");

        let Some((major, minor)) = version.split_once(".") else {
            tracing::info!("Can't split niri version (did it change format?)");
            return false;
        };

        let (Ok(major), Ok(minor)) = (major.parse::<u32>(), minor[..2].parse::<u32>()) else {
            return false;
        };

        return major > 26 || (major == 26 && minor == 12);
    }

    false
}

pub fn get_windows() -> Result<Vec<Window>> {
    let mut socket = match Socket::connect() {
        Ok(s) => s,
        Err(why) => {
            tracing::warn!(
                "Failed to connect to niri socket, window geometry detection won't run: {why:?}"
            );

            return Ok(vec![]);
        }
    };

    let visible_workspace = get_visible_workspace(&mut socket)?;
    let is_visible = |w: &niri_ipc::Window| match visible_workspace {
        Some(id) => w.workspace_id.is_some_and(|wid| wid == id),
        None => true,
    };

    let reply = socket.send(Request::Windows).flatten()?;

    if let Response::Windows(windows) = reply {
        return Ok(windows
            .into_iter()
            .filter(|w| w.layout.tile_pos_in_workspace_view.is_some())
            .filter(is_visible)
            .map(|w| Window {
                outer_rect: Rectangle {
                    x: w.layout.tile_pos_in_workspace_view.unwrap().0,
                    y: w.layout.tile_pos_in_workspace_view.unwrap().1,
                    w: w.layout.tile_size.0,
                    h: w.layout.tile_size.1,
                },
                content_rect: Rectangle {
                    x: w.layout.tile_pos_in_workspace_view.unwrap().0,
                    y: w.layout.tile_pos_in_workspace_view.unwrap().1,
                    w: w.layout.window_size.0 as f64,
                    h: w.layout.window_size.1 as f64,
                },
            })
            .collect());
    }

    Ok(vec![])
}

fn get_visible_workspace(socket: &mut Socket) -> Result<Option<u64>> {
    let reply = socket.send(Request::Workspaces).flatten()?;

    if let Response::Workspaces(workspaces) = reply {
        return Ok(workspaces.into_iter().find(|w| w.is_active).map(|w| w.id));
    }

    Ok(None)
}

//! Replay the active PTY stream and send input and focus-owned sizes.

use std::sync::Arc;

use tokio::sync::watch;
use vessel_app_link::paseo::terminals::{Restore, StreamEvent, TerminalError as Error};
use vessel_app_link::paseo::transport::PaseoClient;
use vessel_app_view::terminal::grid::Scroll;
use vessel_app_view::terminal::{Focus, GridSize, MAX_SEND_BYTES, ScrollbackLines, TerminalModel};
use vessel_proto::ResizeIntent;

use crate::areas::terminal::replay::{refit, replay_all};

use super::{Pane, Screen, ScrollStep, Stage, State, Surface, Worker};

impl Worker {
    pub(super) async fn frame(
        &mut self,
        client: &PaseoClient,
        frame: Result<StreamEvent, Error>,
        output: &watch::Sender<State>,
    ) {
        match frame {
            Ok(StreamEvent::ReplayBegin { size, retained: _ }) => {
                self.state.stage = Stage::Attaching;
                self.pane.model = Some(TerminalModel::new(size, ScrollbackLines::DEFAULT));
            }
            Ok(StreamEvent::ReplayData(bytes)) if self.state.stage == Stage::Attaching => {
                if let Some(model) = self.pane.model.as_mut() {
                    replay_all(model, &bytes);
                }
            }
            Ok(StreamEvent::ReplayEnd) if self.state.stage == Stage::Attaching => {
                if self.pane.model.is_some() {
                    self.ready().await;
                } else {
                    self.bad_replay().await;
                }
            }
            Ok(StreamEvent::Restore(bytes)) => {
                let size = self.surface.size.unwrap_or(GridSize::STANDARD);
                let mut model = TerminalModel::new(size, ScrollbackLines::DEFAULT);
                replay_all(&mut model, &bytes);
                self.pane.model = Some(model);
                self.ready().await;
            }
            Ok(StreamEvent::Output(bytes)) if self.state.stage == Stage::Live => {
                if let Some(model) = self.pane.model.as_mut() {
                    // The Paseo daemon owns PTY query replies, including while the view is absent.
                    replay_all(model, &bytes);
                }
                self.snapshot();
            }
            Ok(StreamEvent::Exited) => {
                self.detach().await;
                self.state.stage = Stage::Exited;
            }
            Err(Error::Lagged) if !self.pane.recovered => {
                if let (Some(terminals), Some(id)) =
                    (self.service(client), self.state.selected.clone())
                {
                    self.detach().await;
                    self.state.stage = Stage::Attaching;
                    self.pane = Pane {
                        scroll: self.pane.scroll,
                        recovered: true,
                        ..Pane::default()
                    };
                    drop(output.send_replace(self.state.clone()));
                    self.attach(&terminals, id, Restore::Visible).await;
                }
            }
            Err(_) => {
                self.detach().await;
                self.fail("Terminal output was interrupted. Select the terminal to reconnect.");
            }
            Ok(StreamEvent::ReplayData(_) | StreamEvent::ReplayEnd | StreamEvent::Output(_)) => {
                self.bad_replay().await;
            }
        }
    }

    async fn bad_replay(&mut self) {
        self.detach().await;
        self.fail("Could not restore terminal output");
    }

    async fn ready(&mut self) {
        self.state.stage = Stage::Live;
        self.pane.recovered = false;
        self.apply_size().await;
        self.snapshot();
    }

    fn snapshot(&mut self) {
        let Some(model) = self.pane.model.as_ref() else {
            return;
        };
        let grid = model.snapshot(self.pane.scroll);
        self.pane.scroll.0 = self.pane.scroll.0.min(grid.history);
        self.state.screen = Some(Arc::new(Screen {
            grid,
            scroll: self.pane.scroll,
            cursor_keys: model.grid().cursor_keys(),
            bracketed: model.grid().bracketed(),
        }));
    }

    pub(super) fn scroll(&mut self, step: ScrollStep) {
        let old = self.pane.scroll.0;
        let limit = self
            .state
            .screen
            .as_ref()
            .map_or(0, |screen| screen.grid.history);
        self.pane.scroll = Scroll(match step {
            ScrollStep::Earlier(lines) => old.saturating_add(lines.0).min(limit),
            ScrollStep::Later(lines) => old.saturating_sub(lines.0),
        });
        self.snapshot();
    }

    pub(super) async fn measure(&mut self, surface: Surface) {
        if surface.focus != self.surface.focus {
            self.pane.claimed = None;
        }
        self.surface = surface;
        if self.state.stage == Stage::Live {
            self.apply_size().await;
            self.snapshot();
        }
    }

    async fn apply_size(&mut self) {
        let Some(size) = self.surface.size else {
            return;
        };
        if let Some(model) = self.pane.model.as_mut() {
            refit(model, Some(size));
        }
        if self.surface.focus != Focus::Held || self.pane.claimed == Some(size) {
            return;
        }
        let Some(stream) = self.stream.as_ref() else {
            return;
        };
        let intent = if self.pane.claimed.is_none() {
            ResizeIntent::Claim
        } else {
            ResizeIntent::Update
        };
        if stream.resize(size, intent).await.is_ok() {
            self.pane.claimed = Some(size);
        } else {
            self.state.error = Some("Could not resize terminal");
        }
    }

    pub(super) async fn input(&mut self, mut text: &str) {
        let Some(stream) = self.stream.as_ref() else {
            return;
        };
        while !text.is_empty() {
            // Split pastes at a UTF-8 boundary because the daemon decodes each frame separately.
            let cut = text.floor_char_boundary(MAX_SEND_BYTES.min(text.len()));
            let Some((chunk, rest)) = text.split_at_checked(cut) else {
                return;
            };
            if stream.input(chunk).await.is_err() {
                self.state.error = Some("Could not send terminal input");
                return;
            }
            text = rest;
        }
        if self.pane.scroll != Scroll::default() {
            self.pane.scroll = Scroll::default();
            self.snapshot();
        }
    }
}

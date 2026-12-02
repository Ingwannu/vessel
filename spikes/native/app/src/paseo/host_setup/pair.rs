//! Present only the authenticated selected daemon's invitation and relay consent.

mod draw;

use gpui::{ClipboardItem, Context, Task};
use vessel_app_link::paseo::{
    host_setup::{DeviceOffer, PairingState, PairingWatch, SetupError, enable_relay, read_pairing},
    transport::{PaseoConnection, PaseoError, PaseoGeneration},
};
use vessel_app_view::devices::qr::Matrix;

use super::{PageContext, follow};

pub(super) struct PairDevice {
    page: PageContext,
    generation: Option<PaseoGeneration>,
    state: State,
    action: Option<Task<()>>,
    watch: Option<Task<()>>,
    invalidated: bool,
    declined: bool,
    _connection: Task<()>,
}

enum State {
    Connecting,
    Offline,
    Loading,
    Consent,
    NeedsEndpoint,
    UpdateRequired,
    Unavailable,
    Declined,
    Offer {
        offer: DeviceOffer,
        matrix: Option<Matrix>,
    },
    Failed {
        error: SetupError,
        action: Action,
    },
}

#[derive(Clone, Copy)]
enum Action {
    Read,
    Enable,
}

impl PairDevice {
    pub(super) fn new(page: PageContext, cx: &mut Context<'_, Self>) -> Self {
        let connection_task = follow(&page.client, Self::connection_changed, cx);
        Self {
            page,
            generation: None,
            state: State::Connecting,
            action: None,
            watch: None,
            invalidated: false,
            declined: false,
            _connection: connection_task,
        }
    }

    fn connection_changed(&mut self, state: &PaseoConnection, cx: &mut Context<'_, Self>) {
        if let PaseoConnection::Connected { generation, server } = state {
            if self.generation == Some(*generation) {
                return;
            }
            self.generation = Some(*generation);
            self.action = None;
            self.watch = None;
            self.invalidated = false;
            if self.declined {
                self.state = State::Declined;
            } else if server.features.daemon_status_rpc {
                self.observe(*generation, cx);
            } else {
                self.state = State::UpdateRequired;
            }
        } else {
            self.generation = None;
            self.action = None;
            self.watch = None;
            self.invalidated = false;
            self.state = if matches!(state, PaseoConnection::Connecting) {
                State::Connecting
            } else {
                State::Offline
            };
        }
        cx.notify();
    }

    fn observe(&mut self, generation: PaseoGeneration, cx: &mut Context<'_, Self>) {
        let client = self.page.client.clone();
        let runtime = self.page.runtime.clone();
        let open = self
            .page
            .runtime
            .spawn(async move { PairingWatch::open(client, runtime, generation).await });
        self.state = State::Loading;
        self.watch = Some(cx.spawn(async move |this, cx| {
            let mut watch = match open.await.unwrap_or(Err(PaseoError::Disconnected.into())) {
                Ok(watch) => watch,
                Err(error) => {
                    let _updated = this.update(cx, |this, cx| {
                        this.observation_failed(generation, error, cx);
                    });
                    return;
                }
            };
            if this
                .update(cx, |this, cx| {
                    if this.is_current(generation) {
                        this.start(Action::Read, cx);
                    }
                })
                .is_err()
            {
                return;
            }
            loop {
                let result = watch.changed().await;
                match result {
                    Ok(()) | Err(SetupError::Transport(PaseoError::EventLagged)) => {
                        if this
                            .update(cx, |this, cx| this.invalidate(generation, cx))
                            .is_err()
                        {
                            break;
                        }
                    }
                    Err(error) => {
                        let _updated = this.update(cx, |this, cx| {
                            this.observation_failed(generation, error, cx);
                        });
                        break;
                    }
                }
            }
        }));
    }

    fn observation_failed(
        &mut self,
        generation: PaseoGeneration,
        error: SetupError,
        cx: &mut Context<'_, Self>,
    ) {
        if self.is_current(generation) {
            self.watch = None;
            self.action = None;
            self.invalidated = false;
            if !self.declined {
                self.state = State::Failed {
                    error,
                    action: Action::Read,
                };
            }
            cx.notify();
        }
    }

    fn retry_offer(&mut self, cx: &mut Context<'_, Self>) {
        if let Some(generation) = self.generation.filter(|current| self.is_current(*current)) {
            if self.watch.is_none() {
                self.observe(generation, cx);
                cx.notify();
            } else {
                self.start(Action::Read, cx);
            }
        }
    }
    fn invalidate(&mut self, generation: PaseoGeneration, cx: &mut Context<'_, Self>) {
        if !self.is_current(generation) || self.declined {
            return;
        }
        if self.action.is_some() {
            self.invalidated = true;
            self.state = State::Loading;
            cx.notify();
        } else {
            self.start(Action::Read, cx);
        }
    }

    fn is_current(&self, generation: PaseoGeneration) -> bool {
        self.generation == Some(generation)
            && matches!(&*self.page.client.connection().borrow(),
                PaseoConnection::Connected { generation: actual, .. } if *actual == generation)
    }

    fn start(&mut self, action: Action, cx: &mut Context<'_, Self>) {
        if self.action.is_some() || self.declined {
            return;
        }
        let Some(generation) = self.generation.filter(|current| self.is_current(*current)) else {
            return;
        };
        self.state = State::Loading;
        let client = self.page.client.clone();
        let request = self.page.runtime.spawn(async move {
            match action {
                Action::Read => read_pairing(&client, generation).await,
                Action::Enable => enable_relay(&client, generation).await,
            }
        });
        self.action = Some(cx.spawn(async move |this, cx| {
            let result = request
                .await
                .unwrap_or(Err(PaseoError::Disconnected.into()));
            let _updated = this.update(cx, |this, cx| {
                this.completed(generation, action, result, cx);
            });
        }));
        cx.notify();
    }

    fn completed(
        &mut self,
        generation: PaseoGeneration,
        action: Action,
        reply: Result<PairingState, SetupError>,
        cx: &mut Context<'_, Self>,
    ) {
        if !self.is_current(generation) || self.declined {
            return;
        }
        self.action = None;
        if std::mem::take(&mut self.invalidated) {
            self.start(Action::Read, cx);
            return;
        }
        self.state = match reply {
            Ok(PairingState::Offer(offer)) => {
                let matrix = Matrix::encode(offer.expose()).ok();
                State::Offer { offer, matrix }
            }
            Ok(PairingState::Consent) => State::Consent,
            Ok(PairingState::NeedsEndpoint) => State::NeedsEndpoint,
            Ok(PairingState::UpdateRequired) => State::UpdateRequired,
            Ok(PairingState::Unavailable) => State::Unavailable,
            Err(error) => State::Failed { error, action },
        };
        cx.notify();
    }

    fn decline(&mut self, cx: &mut Context<'_, Self>) {
        self.declined = true;
        self.state = State::Declined;
        cx.notify();
    }

    fn reopen(&mut self, cx: &mut Context<'_, Self>) {
        self.declined = false;
        if let Some(generation) = self.generation {
            if self.watch.is_none() {
                self.observe(generation, cx);
            } else {
                self.start(Action::Read, cx);
            }
        } else {
            self.state = State::Offline;
            cx.notify();
        }
    }

    fn retry_connection(&self) {
        self.page.client.retry_now();
    }

    fn copy(&self, cx: &mut Context<'_, Self>) {
        if let State::Offer { offer, .. } = &self.state
            && self
                .generation
                .is_some_and(|current| self.is_current(current))
        {
            cx.write_to_clipboard(ClipboardItem::new_string(offer.expose().to_owned()));
        }
    }
}

//! What a handle sends a session: input of either mode, and a structured
//! session's prompts, cancels and queue changes (protocol 10), which take
//! the actor's turn in order with its queue; answers go straight to the
//! agent.

use tokio::sync::{oneshot, watch};
use vessel_proto::conversation::QueueChanged;
use vessel_proto::{
    ContentBlock, Creator, Delivered, Delivery, EventSeq, QueueChange, SessionInput, TerminalInput,
};
use vessel_pty::WindowSize;

use super::{Input, SessionHandle, current};
use crate::delivery::{BackgroundPrompt, Change, Deliver};
use crate::error::{DeliveryError, InputKind, ParkRefusal, SessionError};
use crate::moving::Control;
use crate::parking::Route;

/// An admission decision made in the same actor that admits prompts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdleStop {
    /// The stop has been admitted. Wait for the final status before archiving.
    Stopped,
    /// The actor still has work or cannot currently admit a stop.
    Busy,
}

impl SessionHandle {
    /// Stop a structured session only between turns and with an empty queue.
    ///
    /// # Errors
    /// A session that cannot take actor orders is refused as in [`Self::prompt`].
    pub async fn stop_if_idle(&self) -> Result<IdleStop, SessionError> {
        let route = self.structured("an idle stop")?;
        self.order(route, Control::StopIfIdle).await
    }

    /// Send input to the session.
    ///
    /// Terminal input waits while the program's input queue is full.
    /// Structured input waits until the agent has applied it (and, while the
    /// ACP handshake runs, until it is ready).
    ///
    /// # Errors
    /// [`SessionError::Unsupported`] when the input does not match the
    /// session's mode, [`SessionError::Ended`] once the session has ended,
    /// [`SessionError::Input`] when the agent refuses it (for example a
    /// second answer to a permission request).
    pub async fn send(&self, input: SessionInput) -> Result<(), SessionError> {
        self.accepting_input()?;
        match (&self.0.input, input) {
            (Input::Terminal(pty), SessionInput::Terminal { input }) => {
                let sent = match input {
                    TerminalInput::Data { data } => pty.write(data.into_bytes()).await,
                    TerminalInput::Resize { size, .. } => {
                        pty.resize(WindowSize {
                            cols: size.cols,
                            rows: size.rows,
                        })
                        .await
                    }
                };
                sent.map_err(|vessel_pty::PtyClosed| SessionError::Ended)
            }
            // Protocol 10: prompts and cancels take the actor's turn, in
            // order with the queue (`delivery`).
            (Input::Structured(route), SessionInput::Prompt { content }) => {
                let _started = self
                    .order(route, |reply| {
                        Control::Deliver(Deliver {
                            generation: self.restart_generation(),
                            content,
                            delivery: Delivery::Start,
                            by: Creator::Owner,
                            turn: None,
                            receipt: None,
                            reply,
                        })
                    })
                    .await?;
                Ok(())
            }
            (Input::Structured(_), SessionInput::CancelTurn { turn }) => {
                self.stop(super::SessionStop::Cancel { turn }).await
            }
            (Input::Structured(route), SessionInput::AnswerPermission { id, outcome }) => {
                Ok(current(route)?.answer(id, outcome).await?)
            }
            // Protocol 10: straight to the agent, as a permission answer:
            // it settles a request of the running turn, it starts nothing.
            (Input::Structured(route), SessionInput::AnswerQuestion { id, answer }) => {
                Ok(current(route)?.answer_question(id, answer).await?)
            }
            (
                input_path @ Input::Terminal(_),
                input @ (SessionInput::Prompt { .. }
                | SessionInput::CancelTurn { .. }
                | SessionInput::AnswerPermission { .. }
                | SessionInput::AnswerQuestion { .. }),
            )
            | (input_path @ Input::Structured(_), input @ SessionInput::Terminal { .. }) => {
                Err(SessionError::Unsupported {
                    input: InputKind::of(&input),
                    mode: input_path.mode(),
                })
            }
        }
    }

    /// Deliver a prompt as asked (protocol 10's `session.prompt`); `by`
    /// is who sent it, kept with it if it waits in the queue.
    ///
    /// # Errors
    /// [`SessionError::Delivery`] for an empty prompt or an interrupt whose
    /// turn did not end, [`SessionError::Queue`] when the queue is full,
    /// [`SessionError::Input`] when the agent refuses it (a turn runs for
    /// `start`, it cannot steer), [`SessionError::Terminal`],
    /// [`SessionError::Moving`], [`SessionError::Ended`].
    pub async fn prompt(
        &self,
        content: Vec<ContentBlock>,
        delivery: Delivery,
        by: Creator,
    ) -> Result<Delivered, SessionError> {
        if content.is_empty() {
            return Err(DeliveryError::Empty.into());
        }
        let route = self.structured("a queue")?;
        self.order(route, |reply| {
            Control::Deliver(Deliver {
                generation: self.restart_generation(),
                content,
                delivery,
                by,
                turn: None,
                receipt: None,
                reply,
            })
        })
        .await
    }

    /// Offer a daemon digest directly to a turn boundary. False leaves the
    /// content with the caller, so it can be withdrawn before another offer.
    ///
    /// # Errors
    /// The session ended, cannot accept structured input, or refused it.
    pub async fn offer_background_prompt(
        &self,
        content: Vec<ContentBlock>,
    ) -> Result<bool, SessionError> {
        if content.is_empty() {
            return Err(DeliveryError::Empty.into());
        }
        let route = self.structured("a background digest")?;
        self.order(route, |reply| {
            Control::BackgroundPrompt(BackgroundPrompt {
                generation: self.restart_generation(),
                content,
                reply,
            })
        })
        .await
    }

    /// As [`prompt`](Self::prompt), and which turn the prompt started or
    /// joined (protocol 11's `notify`): the receiver is given the seq of
    /// that turn's `turn_started` record once it is published (for a
    /// queued prompt, when its entry starts a turn), and closes without
    /// one if it never starts a turn (removed from the queue, or the
    /// session ended first).
    ///
    /// # Errors
    /// As [`prompt`](Self::prompt).
    pub async fn prompt_tracked(
        &self,
        content: Vec<ContentBlock>,
        delivery: Delivery,
        by: Creator,
    ) -> Result<(Delivered, oneshot::Receiver<EventSeq>), SessionError> {
        self.prompt_tracked_as(content, delivery, by, None).await
    }

    /// Dispatch an admitted direct start and return its exact durable-log target.
    /// The receipt owner must wait for that target's persistence watermark.
    ///
    /// # Errors
    /// As [prompt](Self::prompt). A missing driver echo leaves delivery uncertain.
    pub async fn prompt_identified(
        &self,
        content: Vec<ContentBlock>,
        by: Creator,
        message: vessel_proto::timeline::ClientMessageId,
    ) -> Result<(Delivered, oneshot::Receiver<EventSeq>), SessionError> {
        self.prompt_tracked_as(content, Delivery::Start, by, Some(message))
            .await
    }

    async fn prompt_tracked_as(
        &self,
        content: Vec<ContentBlock>,
        delivery: Delivery,
        by: Creator,
        receipt: Option<vessel_proto::timeline::ClientMessageId>,
    ) -> Result<(Delivered, oneshot::Receiver<EventSeq>), SessionError> {
        if content.is_empty() {
            return Err(DeliveryError::Empty.into());
        }
        let route = self.structured("a queue")?;
        let (ticket, turn) = oneshot::channel();
        let delivered = self
            .order(route, |reply| {
                Control::Deliver(Deliver {
                    generation: self.restart_generation(),
                    content,
                    delivery,
                    by,
                    turn: Some(ticket),
                    receipt,
                    reply,
                })
            })
            .await?;
        Ok((delivered, turn))
    }

    /// Change the queue (protocol 10's `session.queue`); the queue after,
    /// and how an entry sent now was delivered.
    ///
    /// # Errors
    /// [`SessionError::Delivery`] for an edit with no content;
    /// [`SessionError::Queue`] for an entry no longer queued, an edit from
    /// another revision, a full queue or `send_now` with `queue`; a
    /// `send_now`'s delivery errors, as [`prompt`](Self::prompt);
    /// [`SessionError::Terminal`], [`SessionError::Moving`],
    /// [`SessionError::Ended`].
    pub async fn change_queue(&self, change: QueueChange) -> Result<QueueChanged, SessionError> {
        // An entry is a prompt waiting: it needs content as one does.
        if let QueueChange::Edit { content, .. } = &change
            && content.is_empty()
        {
            return Err(DeliveryError::Empty.into());
        }
        let route = self.structured("a queue")?;
        self.order(route, |reply| {
            Control::Queue(Change {
                generation: self.restart_generation(),
                action: change,
                reply,
            })
        })
        .await
    }

    /// The input route of a live structured session; a terminal session
    /// is refused as parking refuses it (protocol 12).
    pub(super) fn structured_route(
        &self,
        terminal: ParkRefusal,
    ) -> Result<&watch::Receiver<Route>, SessionError> {
        self.accepting_input()?;
        match &self.0.input {
            Input::Terminal(_) => Err(terminal.into()),
            Input::Structured(route) => Ok(route),
        }
    }

    /// The input route of a live structured session.
    pub(crate) fn structured(
        &self,
        what: &'static str,
    ) -> Result<&watch::Receiver<Route>, SessionError> {
        self.accepting_input()?;
        match &self.0.input {
            Input::Terminal(_) => Err(SessionError::Terminal(what)),
            Input::Structured(route) => Ok(route),
        }
    }

    /// Hand an order to the actor and wait for its answer. Refused while
    /// the session moves, as input always was; an order sent as a move
    /// begins waits for it.
    pub(crate) async fn order<T>(
        &self,
        route: &watch::Receiver<Route>,
        order: impl FnOnce(oneshot::Sender<Result<T, SessionError>>) -> Control,
    ) -> Result<T, SessionError> {
        if matches!(*route.borrow(), Route::Moving) {
            return Err(SessionError::Moving);
        }
        let control = self.0.control.as_ref().ok_or(SessionError::Ended)?;
        let (reply, answer) = oneshot::channel();
        let permit = control
            .reserve()
            .await
            .map_err(|_ended| SessionError::Ended)?;
        // Reserve capacity before the lock, then capture generation at the
        // actual enqueue. A stop holds the same lock through its commit and
        // effect; no newer input can slip between those two operations.
        let input = self.0.input_admission.lock().await;
        self.accepting_input()?;
        permit.send(order(reply));
        drop(input);
        answer.await.map_err(|_ended| SessionError::Ended)?
    }

    /// Whether the session's agent is in the middle of a turn (a prompt
    /// already on its way counts); `false` for a terminal session, whose
    /// turns Vessel cannot see. For copying a session's files away
    /// (protocol 6's `session.export`): between turns its transcript is
    /// complete, during one the harness is still appending to it.
    ///
    /// # Errors
    /// [`SessionError::Moving`] while the session moves to another profile,
    /// [`SessionError::Ended`] once its agent's connection has closed.
    pub async fn turn_running(&self) -> Result<bool, SessionError> {
        match &self.0.input {
            Input::Terminal(_) => Ok(false),
            // A parked agent runs no turn (protocol 12).
            Input::Structured(route) if matches!(*route.borrow(), Route::Parked) => Ok(false),
            Input::Structured(route) => Ok(current(route)?.turn_running().await?),
        }
    }
}

/// Reserved bounded actor capacity, before a node awaits fresh authority.
/// Sending consumes it synchronously; dropping it starts no turn.
#[derive(Debug)]
pub struct PromptPermit {
    handle: SessionHandle,
    permit: tokio::sync::mpsc::OwnedPermit<Control>,
    _input: tokio::sync::OwnedMutexGuard<()>,
}
impl PromptPermit {
    /// Admit a Start-only prompt without another await.
    ///
    /// # Errors
    /// The session ended or moved while capacity/authority was awaited.
    pub fn send(
        self,
        content: Vec<ContentBlock>,
        by: Creator,
    ) -> Result<oneshot::Receiver<Result<Delivered, SessionError>>, SessionError> {
        if content.is_empty() {
            return Err(DeliveryError::Empty.into());
        }
        let route = self.handle.structured("a conversation")?;
        if matches!(*route.borrow(), Route::Moving) {
            return Err(SessionError::Moving);
        }
        let (reply, answer) = oneshot::channel();
        let generation = self.handle.restart_generation();
        drop(self.permit.send(Control::Deliver(Deliver {
            generation,
            content,
            delivery: Delivery::Start,
            by,
            turn: None,
            receipt: None,
            reply,
        })));
        Ok(answer)
    }
}
impl SessionHandle {
    /// Reserve the actor's bounded input lane without admitting a prompt.
    ///
    /// # Errors
    /// As [`prompt`](Self::prompt).
    pub async fn reserve_prompt(&self) -> Result<PromptPermit, SessionError> {
        let _route = self.structured("a conversation")?;
        let control = self.0.control.clone().ok_or(SessionError::Ended)?;
        let permit = control
            .reserve_owned()
            .await
            .map_err(|_ended| SessionError::Ended)?;
        let input = std::sync::Arc::clone(&self.0.input_admission)
            .lock_owned()
            .await;
        self.accepting_input()?;
        Ok(PromptPermit {
            handle: self.clone(),
            permit,
            _input: input,
        })
    }
}

impl SessionHandle {
    pub(super) fn accepting_input(&self) -> Result<(), SessionError> {
        if self
            .0
            .admission
            .as_ref()
            .is_some_and(tokio_util::sync::CancellationToken::is_cancelled)
        {
            return Err(SessionError::ShuttingDown);
        }
        if self.0.kill.is_cancelled() || !self.0.info.borrow().status.is_live() {
            return Err(SessionError::Ended);
        }
        Ok(())
    }
}

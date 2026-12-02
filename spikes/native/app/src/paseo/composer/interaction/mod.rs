//! Original-agent permissions, user inputs, and stopping the foreground turn.

mod draw;
mod question;

use std::rc::Rc;

use gpui::{Context, Window};
use vessel_app_link::paseo::{
    composer::interaction::{
        InteractionError, Permission, Response, Snapshot, Turn, respond, stop,
    },
    transport::PaseoGeneration,
};

use self::question::QuestionDraft;
use super::Composer;

#[derive(Default)]
pub(super) struct Controls {
    visible: Option<Rc<Surface>>,
    generation: Option<PaseoGeneration>,
    cards: Vec<Card>,
    visit: Option<Rc<Visit>>,
    stop: Option<Stopping>,
    permission_notice: Option<Outcome>,
}

struct Visit;

struct Surface {
    generation: PaseoGeneration,
    snapshot: Snapshot,
}

struct Card {
    permission: Permission,
    identity: Rc<CardIdentity>,
    question: Option<QuestionDraft>,
    outcome: Option<Outcome>,
}

struct CardIdentity;

struct Stopping {
    turn: Turn,
    identity: Rc<StopIdentity>,
    outcome: Outcome,
}

struct StopIdentity;

enum Outcome {
    Pending,
    Acknowledged,
    Failed(InteractionError),
}

impl Controls {
    fn hide(&mut self) -> bool {
        let was_visible = self.visible.take().is_some();
        self.visit = None;
        self.permission_notice = None;
        was_visible
    }

    fn show(
        &mut self,
        generation: PaseoGeneration,
        snapshot: Snapshot,
        window: &mut Window,
        cx: &mut Context<'_, Composer>,
    ) -> bool {
        if self
            .visible
            .as_ref()
            .is_some_and(|current| current.generation == generation && current.snapshot == snapshot)
        {
            return false;
        }
        if self.generation != Some(generation) {
            let _was_visible = self.hide();
            self.generation = Some(generation);
            self.cards.clear();
            self.stop = None;
        }
        // A completed turn can disappear before its RPC receipt returns.
        // Keep the receipt through that edge, but retire it on a new turn.
        if let (Some(stopping), Some(turn)) = (&self.stop, &snapshot.active_turn)
            && stopping.turn != *turn
        {
            self.stop = None;
        }
        if self.visit.is_none() {
            self.visit = Some(Rc::new(Visit));
        }
        let mut previous = std::mem::take(&mut self.cards);
        self.cards = snapshot
            .pending_permissions
            .iter()
            .map(|permission| {
                if let Some(index) = previous
                    .iter()
                    .position(|card| card.permission == *permission)
                {
                    return previous.remove(index);
                }
                Card {
                    permission: permission.clone(),
                    identity: Rc::new(CardIdentity),
                    question: QuestionDraft::new(permission, window, cx),
                    outcome: None,
                }
            })
            .collect();
        self.visible = Some(Rc::new(Surface {
            generation,
            snapshot,
        }));
        true
    }
}

impl Composer {
    /// Publish the current timeline's authenticated snapshot, or clear its
    /// authority synchronously before selection changes or the stream retires.
    pub(in crate::paseo) fn set_interactions(
        &mut self,
        snapshot: Option<(PaseoGeneration, Snapshot)>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let changed = match snapshot {
            Some((generation, snapshot)) if self.current_generation() == Some(generation) => {
                self.controls.show(generation, snapshot, window, cx)
            }
            Some(_) => false,
            None => self.controls.hide(),
        };
        if changed {
            cx.notify();
        }
    }

    /// Revoke displayed action authority from an observer without needing a window.
    pub(in crate::paseo) fn hide_interactions(&mut self, cx: &mut Context<'_, Self>) {
        if self.controls.hide() {
            cx.notify();
        }
    }

    fn admits_control(&self, source: &Rc<Surface>) -> bool {
        self.current_generation() == Some(source.generation)
            && self
                .controls
                .visible
                .as_ref()
                .is_some_and(|visible| Rc::ptr_eq(visible, source))
    }

    fn admits_permission(&self, source: &Rc<Surface>, index: usize) -> bool {
        self.admits_control(source)
            && self
                .controls
                .cards
                .get(index)
                .is_some_and(|card| card.outcome.is_none())
            && !self
                .controls
                .stop
                .as_ref()
                .is_some_and(|stop| matches!(stop.outcome, Outcome::Pending))
    }

    fn respond_control(
        &mut self,
        source: &Rc<Surface>,
        index: usize,
        response: Response,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if !self.admits_permission(source, index) {
            return;
        }
        let Some(visit) = self.controls.visit.clone() else {
            return;
        };
        let Some(card) = self.controls.cards.get_mut(index) else {
            return;
        };
        card.outcome = Some(Outcome::Pending);
        if let Some(question) = &mut card.question {
            question.lock(window, cx);
        }
        self.controls.permission_notice = None;
        cx.notify();
        let identity = Rc::clone(&card.identity);
        let request_id = card.permission.id.clone();
        let client = self.client.clone();
        let agent_id = self.agent_id.clone();
        let generation = source.generation;
        let task = self.runtime.spawn(async move {
            respond(&client, generation, &agent_id, &request_id, response).await
        });
        cx.spawn(async move |this, cx| {
            let result = task
                .await
                .unwrap_or_else(|error| Err(InteractionError::TaskStopped(error)));
            let _closed = this.update(cx, |composer, cx| {
                composer.permission_finished(generation, &visit, &identity, result, cx);
            });
        })
        .detach();
    }

    fn permission_finished(
        &mut self,
        generation: PaseoGeneration,
        visit: &Rc<Visit>,
        identity: &Rc<CardIdentity>,
        result: Result<(), InteractionError>,
        cx: &mut Context<'_, Self>,
    ) {
        if self.controls.generation != Some(generation) {
            return;
        }
        let same_visit = self.current_generation() == Some(generation)
            && self
                .controls
                .visit
                .as_ref()
                .is_some_and(|current| Rc::ptr_eq(current, visit));
        let current_card = self
            .controls
            .cards
            .iter_mut()
            .find(|card| Rc::ptr_eq(&card.identity, identity));
        match (current_card, result) {
            (Some(card), Ok(())) => card.outcome = Some(Outcome::Acknowledged),
            (Some(card), Err(error)) => card.outcome = Some(Outcome::Failed(error)),
            // The next snapshot can remove the card before the direct reply.
            (None, Ok(())) if same_visit => {
                self.controls.permission_notice = Some(Outcome::Acknowledged);
            }
            (None, Ok(()) | Err(_)) => {}
        }
        cx.notify();
    }

    fn stop_control(&mut self, source: &Rc<Surface>, cx: &mut Context<'_, Self>) {
        if !self.admits_control(source)
            || self
                .controls
                .cards
                .iter()
                .any(|card| matches!(card.outcome, Some(Outcome::Pending)))
        {
            return;
        }
        let Some(turn) = source.snapshot.active_turn.clone() else {
            return;
        };
        if self
            .controls
            .stop
            .as_ref()
            .is_some_and(|stop| stop.turn == turn)
        {
            return;
        }
        let identity = Rc::new(StopIdentity);
        self.controls.stop = Some(Stopping {
            turn,
            identity: Rc::clone(&identity),
            outcome: Outcome::Pending,
        });
        cx.notify();
        let client = self.client.clone();
        let agent_id = self.agent_id.clone();
        let generation = source.generation;
        let task = self
            .runtime
            .spawn(async move { stop(&client, generation, &agent_id).await });
        cx.spawn(async move |this, cx| {
            let result = task
                .await
                .unwrap_or_else(|error| Err(InteractionError::TaskStopped(error)));
            let _closed = this.update(cx, |composer, cx| {
                if let Some(current) = composer.controls.stop.as_mut()
                    && Rc::ptr_eq(&current.identity, &identity)
                {
                    current.outcome = match result {
                        Ok(()) => Outcome::Acknowledged,
                        Err(error) => Outcome::Failed(error),
                    };
                    cx.notify();
                }
            });
        })
        .detach();
    }
}

impl Outcome {
    fn text(&self, action: ActionSummary) -> String {
        match (self, action) {
            (Self::Pending, ActionSummary::Permission) => "Responding…".to_owned(),
            (Self::Pending, ActionSummary::Stop) => "Stopping…".to_owned(),
            (Self::Acknowledged, ActionSummary::Permission) => "Response acknowledged.".to_owned(),
            (Self::Acknowledged, ActionSummary::Stop) => "Stop acknowledged.".to_owned(),
            (Self::Failed(error), _) => error.to_string(),
        }
    }
}

enum ActionSummary {
    Permission,
    Stop,
}

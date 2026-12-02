//! A command the link did not take ([`Unsent`]): what waited on its
//! answer settles, in the app's words, as it does when a machine refuses.
//!
//! [Decision Log]
//! - Purpose: `Link::send` dropped a command its queue did not take and
//!   only logged it, so a card's act, a pairing, a start or a workspace
//!   ask stayed pending with nothing coming (track G1's review,
//!   2026-11-13).
//! - Constraint: the shell sends from `&self` in many places (F's and
//!   G1's screens through `Shell::ask`, the conversation's `act_at`), and
//!   some callers set what waits only after sending (a resume, a start).
//! - Alternatives: settle at each call site (most have no `&mut`, and a
//!   settle there would run before the caller set what waits); wait for
//!   room in the queue (the UI thread would block).
//! - Choice: `Shell::command` submits; a command given back goes on the
//!   shell's own queue ([`receive`]) and settles on the next update,
//!   after the caller's code, through the handler a machine's refusal
//!   reaches, with the answer [`settle`] makes for it. Every caller that
//!   waits on an answer settles without a change of its own, the
//!   workspace screens of tracks F and G1 included.
//! - Cost: the settle comes one update after the send. An act not sent
//!   reads as the node's `unavailable` with the app's sentence as its
//!   words (`ActFailed` keeps its shape, so the board's and the
//!   conversation's matches stay); the devices page already says a full
//!   queue that way.

use tokio::sync::mpsc;
use vessel_app_kit::ui::{AsyncApp, WeakEntity};
use vessel_app_link::agents::AgentsError;
use vessel_app_link::attachments::{Answer, Files, Step};
use vessel_app_link::{ActAnswer, ActFailed, Command, Event, Rejected, Unsent, devices};
use vessel_app_view::composer::tray::{self, Again};
use vessel_app_view::idle_release;
use vessel_app_view::machine_book::Failure;
use vessel_app_view::workspace::problem::Problem;
use vessel_proto::{ErrorCode, SessionId};

use crate::shell::Shell;

/// How a command the link did not take settles.
#[derive(Debug)]
pub(crate) enum Settle {
    /// Actor bookkeeping has no UI request or result to fabricate.
    Ignore,
    /// The answer a refusal would bring: what waits on it settles as it
    /// does for that.
    Answer(Box<Event>),
    /// A prompt the composer had emptied: its text goes back.
    Prompt {
        /// The session it was for.
        session: SessionId,
        /// What was typed.
        text: String,
    },
    /// Nothing waits on an answer: the words are said once.
    Say,
}

/// An agents call the link did not take, as the devices page says it: a
/// full queue is the page's own "busy, try again", a stopped link the
/// machine's lost connection.
const fn agents_error(why: Rejected) -> AgentsError {
    match why {
        Rejected::Full => AgentsError::Busy,
        Rejected::Closed => AgentsError::Disconnected,
    }
}

fn act_error(code: Option<ErrorCode>, words: &str) -> ActFailed {
    ActFailed {
        code,
        message: words.to_owned(),
    }
}

/// How `unsent` settles; `words`, the app's sentence for it, in the
/// person's language.
pub(crate) fn settle(unsent: Unsent, words: &str) -> Settle {
    let said = || words.to_owned();
    let why = unsent.why;
    let event = match *unsent.command {
        Command::Usage(ask) => usage_refused(ask, why),
        Command::Schedules(request) => crate::areas::schedules::refuse(request, why),
        Command::ScheduleForm(request) => crate::areas::schedules::refuse_form(request, why),
        Command::SessionAccess(access) => access.refused(act_error(None, words)),
        Command::SessionLifecycle(request) => {
            Event::SessionLifecycle(vessel_app_link::sessions::lifecycle::Answer {
                ticket: request.ticket,
                result: Err(vessel_app_link::sessions::lifecycle::Failure::Unsent),
            })
        }
        Command::Sessions(ask) => {
            Event::Sessions(ask.refused(vessel_app_link::sessions::Failure::Busy))
        }
        Command::Create(ask) => Event::Creation(ask.refused(creation_failure(why))),
        Command::History(ask) => Event::History(vessel_app_link::history::Answer::refused(
            ask,
            vessel_app_view::history::Problem::Unsent,
        )),
        Command::Labels(request) => Event::Labels(request.refused(labels_failure(why))),
        Command::WorkspaceTitle(request) => Event::WorkspaceTitle(request.refused()),
        Command::RetireConnection(_tag) => return Settle::Ignore,
        // A viewed terminal's clear or a session's inbox read: the next view
        // asks again, unseen. A notice's click that finds no holder opens
        // nothing, as before it asked.
        Command::ClearTerminalAttention { .. } | Command::ReadInbox(_) => return Settle::Ignore,
        Command::LocateTerminal(_locate) => return Settle::Ignore,
        Command::CodeSource(request) => {
            Event::CodeSource(Box::new(request.refused(Problem::Unsent)))
        }
        Command::Agents {
            machine, request, ..
        } => Event::Agents {
            machine,
            request,
            answer: Err(agents_error(why)),
        },
        Command::Machines(ask) => Event::Machines(ask.refused(Failure::Unsent)),
        Command::Sync { ticket, .. } => Event::Sync(vessel_app_link::sync::Answer {
            ticket,
            result: Err(vessel_app_link::sync::rejected(why)),
        }),
        Command::Devices {
            context,
            ticket,
            ask,
        } => Event::Devices(ask.rejected(context, ticket, devices::rejected(why))),
        Command::NodeSettings(ask) => Event::NodeSettings(ask.refused(idle_problem(why))),
        Command::TerminalProfiles(ask) => Event::TerminalProfiles(ask.refused(match why {
            Rejected::Full => {
                vessel_app_view::terminal_profiles::Problem::Refused(ErrorCode::Unavailable)
            }
            Rejected::Closed => vessel_app_view::terminal_profiles::Problem::Offline,
        })),
        Command::Diagnostics(ask) => Event::Diagnostics(ask.refused(diagnostics_problem(why))),
        Command::Plugins(ask) => Event::Plugins(ask.refused(plugins_problem(why))),
        Command::PluginCatalog(ask) => Event::PluginCatalog(ask.refused(plugins_problem(why))),
        Command::Start { .. } => Event::Failed(said()),
        Command::Options { machine, harness } => Event::Options {
            machine,
            harness,
            outcome: Err(said()),
        },
        Command::Resume { session, .. } => Event::ResumeFailed {
            session,
            why: said(),
        },
        Command::Act {
            machine,
            session,
            act,
        } => act_unsent(machine, session, &act, said()),
        Command::Pair { .. } => Event::PairFailed(vessel_app_view::pairing::PairProblem::Unsent),
        Command::Workspace { machine, ask } => Event::Workspace {
            machine,
            answer: ask.refused(&Problem::Unsent),
        },
        Command::Download(download) => {
            download.refuse(Problem::Unsent);
            return Settle::Ignore;
        }
        // The machine's page never asked: said under the Messages group as
        // that machine's failure, in the app's words.
        Command::Search(ask) => search_refused(ask, said()),
        Command::Claims(ask) => Event::Claims(ask.failed()),
        Command::TerminalClaims(ask) => Event::TerminalClaims(ask.failed()),
        Command::Terminals(ask) => return settle_terminals(ask),
        Command::PreferenceStore(ask) => Event::PreferenceStore(ask.unavailable()),
        Command::Prompt { session, text, .. } => return Settle::Prompt { session, text },
        Command::Files(command) => return settle_files(command, words),
        Command::Open { .. }
        | Command::Stop { .. }
        | Command::Answer { .. }
        | Command::Reload
        | Command::SavePrefs(_)
        | Command::SaveRememberedPrefs(_)
        | Command::KeepCommands { .. }
        | Command::SaveDrafts(_) => return Settle::Say,
    };
    Settle::Answer(Box::new(event))
}

/// An act that never left: answered as the machine's `unavailable`, with the
/// app's sentence. Kept out of [`settle`] for its length (the match grows
/// with every command).
fn act_unsent(
    machine: String,
    session: SessionId,
    act: &vessel_app_link::Act,
    message: String,
) -> Event {
    Event::Acted(ActAnswer {
        terminal: act.terminal_opening().cloned(),
        machine,
        session,
        kind: act.kind(),
        result: Err(ActFailed {
            code: Some(ErrorCode::Unavailable),
            message,
        }),
    })
}

/// A search never sent: said under the Messages group as that machine's
/// failure.
fn search_refused(ask: vessel_app_link::search::Ask, message: String) -> Event {
    Event::Searched(vessel_app_link::search::Answer {
        machine: ask.machine,
        ticket: ask.ticket,
        result: Err(vessel_app_link::search::Refusal::Failed {
            code: Some(ErrorCode::Unavailable),
            message,
        }),
    })
}

/// A terminal tab's request never sent settles as if its machine were not
/// connected; an unfollow waits on nothing.
fn settle_terminals(ask: vessel_app_link::terminals::Ask) -> Settle {
    ask.refused(vessel_app_view::terminal_tabs::Failure::Offline)
        .map_or(Settle::Ignore, |answer| {
            Settle::Answer(Box::new(Event::Terminals(answer)))
        })
}

/// A machine-settings request never sent, as its page says it.
fn idle_problem(why: Rejected) -> idle_release::Problem {
    match why {
        Rejected::Full => idle_release::Problem::Refused(ErrorCode::Unavailable),
        Rejected::Closed => idle_release::Problem::Offline,
    }
}

/// A diagnostics call never sent, as its dialog says it.
fn diagnostics_problem(why: Rejected) -> vessel_app_view::diagnostics::Problem {
    use vessel_app_view::diagnostics::Problem;
    match why {
        Rejected::Full => Problem::Refused(ErrorCode::Unavailable),
        Rejected::Closed => Problem::Offline,
    }
}

/// A plugin call never sent: a full queue is the node's "busy, try again",
/// a stopped link no connection (nothing was sent either way).
const fn plugins_problem(why: Rejected) -> vessel_app_view::plugins::Problem {
    use vessel_app_view::plugins::Problem;
    match why {
        Rejected::Full => Problem::Refused {
            code: ErrorCode::Unavailable,
            message: None,
        },
        Rejected::Closed => Problem::Offline,
    }
}

/// A creation the link gave back: a full queue or a stopped link.
const fn creation_failure(why: Rejected) -> vessel_app_view::creation::Failure {
    match why {
        Rejected::Full => vessel_app_view::creation::Failure::QueueFull,
        Rejected::Closed => vessel_app_view::creation::Failure::Offline,
    }
}

/// A labels command the link gave back: a full queue is a failed update
/// to try again, a stopped link the host offline.
const fn labels_failure(why: Rejected) -> vessel_app_view::labels::Failure {
    match why {
        Rejected::Full => vessel_app_view::labels::Failure::Update,
        Rejected::Closed => vessel_app_view::labels::Failure::Offline,
    }
}

/// As the devices page: a full queue is the usage page's "busy", a stopped
/// link its machine offline. Kept out of `settle` so that match stays one
/// line per command under the length lint.
fn usage_refused(ask: vessel_app_link::usage::Ask, why: Rejected) -> Event {
    Event::Usage(ask.refused(match why {
        Rejected::Full => vessel_app_view::usage::RequestFailure::Busy,
        Rejected::Closed => vessel_app_view::usage::RequestFailure::Offline,
    }))
}

/// The commands the link gave back, into the shell, until it closes.
pub(crate) async fn receive(
    this: WeakEntity<Shell>,
    mut returned: mpsc::UnboundedReceiver<Unsent>,
    cx: &mut AsyncApp,
) {
    while let Some(unsent) = returned.recv().await {
        if this
            .update(cx, |shell, cx| shell.unsent(unsent, cx))
            .is_err()
        {
            return;
        }
    }
}

/// Preserve the attachment's original correlated refusal without a second sender.
fn settle_files(command: Files, words: &str) -> Settle {
    let said = || words.to_owned();
    let answer = match command {
        Files::Create(_) => return Settle::Answer(Box::new(Event::Failed(said()))),
        Files::Suggest(vessel_app_link::mentions::Ask::Root(ask)) => {
            Answer::Root(vessel_app_link::mentions::RootAnswer {
                ask,
                result: Err(vessel_app_view::composer::mentions::Failure::Offline),
            })
        }
        Files::Suggest(vessel_app_link::mentions::Ask::Suggestions(request)) => {
            Answer::Suggestions(vessel_app_link::mentions::Answer {
                request,
                result: Err(vessel_app_view::composer::mentions::Failure::Offline),
            })
        }
        Files::Prompt(prompt) => {
            return Settle::Prompt {
                session: prompt.session,
                text: prompt.text.clone(),
            };
        }
        Files::ObservePrompt(lookup) => Answer::Receipt {
            lookup,
            accepted: None,
        },
        // A file the link never took: failed, to be tried again.
        Files::Send(attach) => Answer::Upload {
            message: attach.message,
            session: attach.session,
            key: attach.key,
            step: Step::Failed {
                problem: tray::Problem::Node(said()),
                again: Again::Restart,
            },
        },
        // A sent image the link never read: no picture this time.
        Files::Capabilities(ask) => Answer::Capabilities {
            ask,
            result: Err(vessel_app_link::attachments::CapabilityFailure::Offline),
        },
        Files::Wake(wake) => Answer::Woke {
            message: wake.message,
            session: wake.session,
            outcome: vessel_app_link::attachments::WakeOutcome::Refused,
        },
        Files::Read(sent) => Answer::Read { sent, bytes: None },
    };
    Settle::Answer(Box::new(Event::Files(answer)))
}

#[cfg(test)]
mod tests {
    use vessel_app_link::workspace::{Answer, Ask, ProjectAsk};
    use vessel_app_link::{Act, ActKind, Command, Event, Link, Rejected};
    use vessel_app_view::Lang;
    use vessel_app_view::workspace::projects::ProjectsView;
    use vessel_proto::{ErrorCode, SessionId};

    use super::{Settle, settle};

    const WORDS: &str = "Could not send. Try again.";

    #[test]
    fn labels_queue_refusal_keeps_host_ticket_and_operation_kind() {
        use vessel_app_link::labels::{Answer, Command as LabelCommand};
        use vessel_app_view::labels::{Failure, Tickets};
        let context = vessel_app_view::connection::ConnectionEpochs::default()
            .admit(
                vessel_app_view::connection::MachineKey::from_book("fixture"),
                vessel_proto::NodeId::random(),
            )
            .unwrap();
        let ticket = Tickets::default().issue().unwrap();
        let ask = LabelCommand::InspectDelete("Ready".parse().unwrap());
        let Settle::Answer(event) = settle(
            vessel_app_link::Unsent::new(
                Rejected::Closed,
                Command::Labels(vessel_app_link::labels::Request {
                    context: context.clone(),
                    ticket,
                    ask,
                }),
            ),
            WORDS,
        ) else {
            panic!("an inspection settles through its typed result");
        };
        let Event::Labels(answer) = *event else {
            panic!("a label result");
        };
        assert_eq!((answer.context, answer.ticket), (context, ticket));
        assert!(matches!(
            answer.answer,
            Answer::Inspected(Err(Failure::Offline))
        ));
    }

    fn list() -> Command {
        Command::Workspace {
            machine: "laptop".to_owned(),
            ask: Ask::Project(ProjectAsk::List),
        }
    }

    /// The queue full: the command comes back, and the projects it asked
    /// for stop loading and say why in the app's words.
    #[test]
    fn a_full_queue_gives_the_ask_back_and_its_row_settles() {
        let (link, _inbox) = Link::detached(1).expect("a runtime");
        assert!(link.submit(list()).is_ok(), "the first fills the queue");
        let unsent = link.submit(list()).expect_err("a full queue gives it back");
        assert_eq!(unsent.why, Rejected::Full);
        let Settle::Answer(event) = settle(unsent, WORDS) else {
            panic!("an ask settles as its answer");
        };
        let Event::Workspace {
            machine,
            answer: Answer::Projects(result),
        } = *event
        else {
            panic!("a project list settles as a project list");
        };
        assert_eq!(machine, "laptop");
        let ProjectsView::Failed(problem) = ProjectsView::listed(result) else {
            panic!("the list no longer loads");
        };
        assert_eq!(Lang::En.workspace().problem(&problem), WORDS);
        assert_eq!(
            Lang::Ko.workspace().problem(&problem),
            "보내지 못했습니다. 다시 시도하세요."
        );
    }

    /// The link stopped: an act comes back as the answer its row waits
    /// for (the same machine, session and kind), refused with the words.
    #[test]
    fn a_stopped_link_settles_the_act_it_was_asked() {
        let (link, inbox) = Link::detached(1).expect("a runtime");
        drop(inbox);
        let session = SessionId::random();
        let unsent = link
            .submit(Command::Act {
                machine: "laptop".to_owned(),
                session,
                act: Act::StartAgain,
            })
            .expect_err("a stopped link gives it back");
        assert_eq!(unsent.why, Rejected::Closed);
        let Settle::Answer(event) = settle(unsent, WORDS) else {
            panic!("an act settles as its answer");
        };
        let Event::Acted(answer) = *event else {
            panic!("an act settles as an act's answer");
        };
        assert_eq!(
            (answer.machine.as_str(), answer.session, answer.kind),
            ("laptop", session, ActKind::StartAgain)
        );
        let failed = answer.result.expect_err("refused");
        assert_eq!(failed.code, Some(ErrorCode::Unavailable));
        assert_eq!(failed.message, WORDS);
    }

    /// A terminal read retains ownership even before a node can receive it.
    #[test]
    fn terminal_history_queue_refusal_keeps_its_opening_identity() {
        let (link, inbox) = Link::detached(1).expect("a runtime");
        drop(inbox);
        let session = SessionId::random();
        let opening = vessel_app_link::TerminalOpening::new("laptop".parse().unwrap(), session);
        let act = Act::TerminalLog {
            opening: opening.clone(),
            until: vessel_app_view::timeline::Until::Time(chrono::DateTime::UNIX_EPOCH),
        };
        let unsent = link
            .submit(Command::Act {
                machine: "laptop".into(),
                session,
                act,
            })
            .unwrap_err();
        let Settle::Answer(event) = settle(unsent, WORDS) else {
            panic!("an act receipt");
        };
        let Event::Acted(answer) = *event else {
            panic!("an act receipt");
        };
        assert_eq!(answer.terminal, Some(opening));
        assert!(answer.result.is_err());
    }

    #[test]
    fn internal_retirement_never_fabricates_an_answer_or_user_notice() {
        const COMMAND_CAPACITY: usize = 1;
        let (link, inbox) = Link::detached(COMMAND_CAPACITY).unwrap();
        drop(inbox);
        let context = vessel_app_view::connection::ConnectionEpochs::default()
            .admit(
                vessel_app_view::connection::MachineKey::from_book("laptop"),
                vessel_proto::NodeId::random(),
            )
            .unwrap();
        let unsent = link
            .submit(Command::RetireConnection(context.tag()))
            .unwrap_err();
        assert!(matches!(settle(unsent, WORDS), Settle::Ignore));
    }

    /// A prompt keeps its text; a command nothing waits on is said.
    #[test]
    fn a_prompt_comes_back_with_its_text() {
        let (link, inbox) = Link::detached(1).expect("a runtime");
        drop(inbox);
        let session = SessionId::random();
        let unsent = link
            .submit(Command::Prompt {
                machine: "laptop".to_owned(),
                session,
                text: "fix the test".to_owned(),
                delivery: vessel_proto::Delivery::Queue,
            })
            .expect_err("given back");
        let Settle::Prompt {
            session: for_session,
            text,
        } = settle(unsent, WORDS)
        else {
            panic!("a prompt settles as a prompt");
        };
        assert_eq!((for_session, text.as_str()), (session, "fix the test"));
        let reload = link.submit(Command::Reload).expect_err("given back");
        assert!(matches!(settle(reload, WORDS), Settle::Say));
    }
}

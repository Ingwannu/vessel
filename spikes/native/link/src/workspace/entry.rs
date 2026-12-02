//! Preserve legacy read routing; creation alone requires a captured admission.
use super::{Answer, Ask, Hub, ProjectAsk, Reply, StartEnded, calls, start};
use crate::{State, connections::RequestFailure};
use vessel_app_view::{
    connection::ConnectionContext,
    creation::Failure,
    workspace::{file_ticket::FileTicket, problem::Problem},
};
use vessel_proto::registry::CreateProjectDirectory;

impl State {
    fn workspace_background(&self, machine: String, ask: super::background::Ask) {
        let selected = (ask.context.machine().as_str() == machine)
            .then(|| self.selected_connection(&ask.context).ok())
            .flatten();
        let reply = Reply {
            machine,
            events: self.events.clone(),
        };
        drop(tokio::spawn(async move {
            let answered = match selected {
                Some(selected) => super::background::run(selected, ask).await,
                None => ask.refused(&Problem::Gone(String::new())),
            };
            reply.send(Answer::Background(answered)).await;
        }));
    }

    pub(crate) fn workspace(&self, machine: String, ask: Ask) {
        if let Ask::Background(ask) = ask {
            self.workspace_background(machine, ask);
            return;
        }
        if let Ask::Directory(ask) = ask {
            let selected = (ask.context.machine().as_str() == machine)
                .then(|| self.selected_connection(&ask.context).ok())
                .flatten();
            let reply = Reply {
                machine,
                events: self.events.clone(),
            };
            drop(tokio::spawn(async move {
                let result = match selected {
                    Some(selected) => super::directory::run(selected, ask).await,
                    None => ask.refused(Problem::Unsent),
                };
                reply.send(Answer::Directory(result)).await;
            }));
            return;
        }
        if let Ask::Project(ProjectAsk::CreateDirectory {
            context,
            ticket,
            ask,
        }) = ask
        {
            self.create_project_directory(machine, context, ticket, ask);
            return;
        }
        let Ask::Start(starting) = ask else {
            let events = self.events.clone();
            if let Ask::ProjectFlow { host, .. } = &ask
                && (host.machine().as_str() != machine || self.selected_connection(host).is_err())
            {
                Hub::refuse(machine, ask, Problem::Unsent, events);
                return;
            }
            match self.client(&machine) {
                Ok(client) => self.workspace.ask(client.clone(), machine, ask, events),
                Err(error) => Hub::refuse(machine, ask, Problem::Gone(error.to_string()), events),
            }
            return;
        };
        let selected = (starting.creation.context.machine().as_str() == machine)
            .then(|| self.selected_connection(&starting.creation.context))
            .and_then(Result::ok);
        if let Some(selected) = selected {
            start::start_on(selected, *starting, self.events.clone());
        } else {
            let reply = Reply {
                machine,
                events: self.events.clone(),
            };
            drop(tokio::spawn(async move {
                reply
                    .send(Answer::StartEnded {
                        key: starting.key,
                        ended: StartEnded::Refused(Failure::Refused(
                            vessel_proto::ErrorCode::Conflict,
                        )),
                    })
                    .await;
            }));
        }
    }

    fn create_project_directory(
        &self,
        machine: String,
        context: ConnectionContext,
        ticket: FileTicket,
        ask: CreateProjectDirectory,
    ) {
        let selected = (context.machine().as_str() == machine)
            .then(|| self.selected_connection(&context).ok())
            .flatten();
        let reply = Reply {
            machine,
            events: self.events.clone(),
        };
        drop(tokio::spawn(async move {
            let result = match selected {
                Some(selected) => selected.call(ask).await.map_err(|error| match error {
                    RequestFailure::Call(error) => calls::problem(&error),
                    RequestFailure::Refused(_) => Problem::Gone(String::new()),
                }),
                None => Err(Problem::Gone(String::new())),
            };
            reply
                .send(Answer::DirectoryCreated {
                    context,
                    ticket,
                    result,
                })
                .await;
        }));
    }
}

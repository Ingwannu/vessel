//! The selected-host command and its browser-safe response shape at the shell.

use gpui::TestAppContext;
use vessel_app_link::{Link, machines::Answer};
use vessel_app_view::machines::Transport;

use super::*;

fn saved(name: Name) -> vessel_app_link::machines::Machine {
    vessel_app_link::machines::Machine {
        name,
        transport: Transport::Direct,
        default: false,
        node: None,
        protocol: None,
        routes: Vec::new(),
    }
}

#[gpui::test]
fn selected_connection_retry_shows_refusal_then_restores_same_machine(cx: &mut TestAppContext) {
    crate::shell::language_tests::init(cx);
    let (link, mut commands) = Link::detached(16).unwrap();
    let (shell, cx) = cx.add_window_view(move |window, cx| Shell::with_test_link(window, cx, link));
    shell.update_in(cx, |shell, window, cx| {
        let name = Name::parse("studio").unwrap();
        shell.fleet.machines = vec![
            Machine::unreachable("another".to_owned(), "synthetic down"),
            Machine::unreachable(name.as_str().to_owned(), "synthetic down"),
        ];
        shell.open_settings(Some(Section::Connections), window, cx);
        shell.areas.settings.machine = Some(name.as_str().to_owned());
        shell.areas.settings.book.book = Some(vec![saved(name.clone())]);
        let mut take_retry = || loop {
            if let Command::Machines(Ask::RetrySelected(request)) = commands.try_recv().unwrap() {
                return request;
            }
        };
        shell.retry_connection(&name, cx);
        let refused = take_retry();
        assert_eq!(refused.machine, name);
        shell.machines_answer(
            Answer::Retried {
                request: refused.clone(),
                result: Err(Failure::Unsent),
            },
            cx,
        );
        assert_eq!(
            shell.areas.settings.book.retry.last,
            Some((name.clone(), Err(Failure::Unsent)))
        );

        shell.retry_connection(&name, cx);
        let current = take_retry();
        assert_ne!(current.ticket, refused.ticket);
        let mut online = Machine::unreachable(name.as_str().to_owned(), "fixture");
        online.reach = Reach::Online;
        shell.machines_answer(
            Answer::Retried {
                request: refused,
                result: Ok(Box::new(online.clone())),
            },
            cx,
        );
        assert_eq!(
            shell.areas.settings.book.retry.pending.as_ref(),
            Some(&current)
        );
        shell.machines_answer(
            Answer::Retried {
                request: current,
                result: Ok(Box::new(online)),
            },
            cx,
        );
        assert_eq!(shell.areas.settings.machine.as_deref(), Some(name.as_str()));
        assert_eq!(
            super::super::super::choices::chosen_machine(shell)
                .unwrap()
                .reach,
            Reach::Online
        );
        assert!(matches!(
            shell.fleet.machines[0].reach,
            Reach::Unreachable(_)
        ));
    });
}

//! The real Settings combobox callback with synthetic book and fleet answers.

use gpui::TestAppContext;
use vessel_app_kit::Scheme;
use vessel_app_link::machines::{Answer, Machine as BookMachine};
use vessel_app_view::machine_book::{Edit, Name};
use vessel_app_view::machines::Transport;
use vessel_app_view::{Machine, Reach};
use vessel_proto::{NodeId, NodeInfo, NodeState, ProtocolRange};

use super::*;

const FIRST: &str = "studio-east";
const SECOND: &str = "studio-west";

fn node_info(id: NodeId) -> NodeInfo {
    NodeInfo {
        id,
        name: "Studio".into(),
        hostname: "fixture".into(),
        os: "linux".into(),
        arch: "x86_64".into(),
        version: "0.0.0".into(),
        protocol: ProtocolRange::CURRENT,
        started_at: chrono::DateTime::UNIX_EPOCH,
        state: NodeState::Serving,
        public_key: None,
        timezone: None,
    }
}

fn fixture(alias: &str) -> (Machine, BookMachine) {
    let id = NodeId::random();
    let mut machine = offline(alias);
    machine.reach = Reach::Online;
    machine.node = Some(id);
    let entry = BookMachine {
        name: Name::parse(alias).unwrap(),
        transport: Transport::Direct,
        default: false,
        node: Some(node_info(id)),
        protocol: None,
        routes: Vec::new(),
    };
    (machine, entry)
}

fn offline(alias: &str) -> Machine {
    Machine::unreachable(alias.to_owned(), "synthetic reconnect")
}

#[gpui::test]
fn machine_picker_holds_the_rendered_alias_through_reorder_and_late_book_answers(
    cx: &mut TestAppContext,
) {
    crate::shell::language_tests::init(cx);
    let (shell, cx) = cx.add_window_view(Shell::without_io);
    shell.update_in(cx, |shell, window, cx| {
        let (first, first_book) = fixture(FIRST);
        let (second, second_book) = fixture(SECOND);
        let original_book = vec![first_book, second_book];
        assert_ne!(first.node, second.node);
        assert_eq!(
            original_book[0].node.as_ref().unwrap().name,
            original_book[1].node.as_ref().unwrap().name
        );
        shell.fleet.machines = vec![first.clone(), second.clone()];
        shell.open_settings(Some(Section::Overview), window, cx);
        shell.settle_book(window);
        shell.machines_answer(Answer::Read(Ok(original_book.clone())), cx);
        shell.open_list(List::Machine, window, cx);
        let rows = choices::rows(List::Machine, shell, &Tokens::of(Scheme::Dark));
        assert_eq!(&*rows[0].label, FIRST);
        assert_eq!(&*rows[1].label, SECOND);
        let rendered = choices::list_handlers(List::Machine, shell);

        // The clicked row was west at index 1. West has moved to index 0
        // and is reconnecting before the callback is delivered.
        shell.fleet.machines = vec![offline(SECOND), first];
        (rendered.chose)(shell, 1, window, cx);
        assert_eq!(shell.areas.settings.machine.as_deref(), Some(SECOND));
        assert_eq!(chosen_machine(shell).unwrap().name, SECOND);

        shell.machines_answer(Answer::Read(Ok(original_book)), cx);
        shell.machines_answer(
            Answer::Edited {
                edit: Edit::Rename {
                    from: Name::parse(FIRST).unwrap(),
                    to: Name::parse("studio-renamed").unwrap(),
                },
                result: Ok(()),
            },
            cx,
        );
        assert_eq!(shell.areas.settings.machine.as_deref(), Some(SECOND));
        let reconnected_node = second.node;
        shell.fleet.machines = vec![offline("studio-renamed"), second];
        let selected = chosen_machine(shell).unwrap();
        assert_eq!(selected.name, SECOND);
        assert_eq!(selected.node, reconnected_node);
    });
}

#[gpui::test]
fn machine_picker_refuses_a_removed_or_replaced_rendered_entry(cx: &mut TestAppContext) {
    crate::shell::language_tests::init(cx);
    let (shell, cx) = cx.add_window_view(Shell::without_io);
    shell.update_in(cx, |shell, window, cx| {
        shell.open_settings(None, window, cx);
        shell.areas.settings.machine = Some(FIRST.to_owned());
        for latest in [
            vec![offline(FIRST)],
            vec![offline(FIRST), fixture(SECOND).0],
        ] {
            shell.fleet.machines = vec![offline(FIRST), fixture(SECOND).0];
            shell.open_list(List::Machine, window, cx);
            let rendered = choices::list_handlers(List::Machine, shell);
            shell.fleet.machines = latest;
            (rendered.chose)(shell, 1, window, cx);
            assert_eq!(shell.route, Route::Settings);
            assert_eq!(shell.areas.settings.machine.as_deref(), Some(FIRST));
        }
    });
}

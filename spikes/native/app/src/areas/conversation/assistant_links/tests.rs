//! GPUI clicks in actual assistant replies with a filesystem fixture and a recording launcher.

use std::path::Path;

use chrono::DateTime;
use gpui::{Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext, point, px, size};
use vessel_app_view::connection::{ConnectionEpochs, MachineKey};
use vessel_app_view::open_targets::guard::desktop_path;
use vessel_app_view::{Card, Machine};
use vessel_proto::{
    AgentEvent, ContentBlock, EventRecord, EventSeq, NodeId, SessionEvent, SessionId,
};

use super::*;
use crate::areas::session::Open;
use crate::areas::workspace::{Launched, Recording, Scratch, record_launches_with_home};

struct Chat<'a> {
    shell: Entity<Shell>,
    cx: &'a mut VisualTestContext,
    session: SessionId,
    launcher: Arc<Recording>,
}

fn chat<'a>(cx: &'a mut TestAppContext, root: &Path, home: &Path, local: bool) -> Chat<'a> {
    crate::shell::language_tests::init(cx);
    let (shell, cx) = cx.add_window_view(Shell::without_io);
    cx.simulate_resize(size(px(1280.0), px(840.0)));
    let session = SessionId::random();
    let launcher = shell.update_in(cx, |shell, window, cx| {
        window.activate_window();
        let context = crate::areas::labels::fixtures::install(shell);
        let mut machine = Machine::unreachable("fixture".to_owned(), "fixture");
        machine.node = Some(context.node());
        machine.connection_epoch = Some(context.epoch());
        let mut card = Card {
            session,
            structured: true,
            live: true,
            title: "Folder links".to_owned(),
            machine: machine.name.clone(),
            agent: "Fixture".to_owned(),
            lane: None,
            phrase: vessel_app_view::Phrase::Starting,
            attention: vessel_app_view::Attention::AtRest,
            at: DateTime::UNIX_EPOCH,
            detail: vessel_app_view::board::CardDetail::default(),
        };
        card.detail.cwd = Some(root.display().to_string());
        let open = Open::of(&card);
        machine.sessions = vec![card];
        shell.fleet.machines = vec![machine];
        if local {
            shell.add_flow_this_computer(vec![context.node()], cx);
        }
        shell.open_session(open, window, cx);
        record_launches_with_home(shell, root, Some(home))
    });
    Chat {
        shell,
        cx,
        session,
        launcher,
    }
}

fn reply(shell: &mut Shell, session: SessionId, seq: u64, text: &str) {
    assert!(shell.areas.conversation.take(
        &session,
        &[EventRecord {
            seq: EventSeq::new(seq),
            at: DateTime::UNIX_EPOCH,
            event: SessionEvent::Agent {
                event: AgentEvent::MessageChunk {
                    content: ContentBlock::Text {
                        text: text.to_owned()
                    },
                },
            },
        }]
    ));
}

impl Chat<'_> {
    fn message(&mut self, text: &str) {
        self.shell.update(self.cx, |shell, cx| {
            shell.areas.conversation.clear();
            shell.areas.conversation.open("fixture", self.session);
            reply(shell, self.session, 1, text);
            cx.notify();
        });
        self.cx.run_until_parked();
    }

    fn click(&mut self, button: MouseButton) -> bool {
        let Some(bounds) = self.cx.debug_bounds("assistant-reply-0") else {
            return false;
        };
        let at = point(
            px(f32::from(bounds.left()).mul_add(1.0, 5.0)),
            px(f32::from(bounds.top()).mul_add(1.0, 8.0)),
        );
        self.cx.simulate_mouse_down(at, button, Modifiers::none());
        self.cx.simulate_mouse_up(at, button, Modifiers::none());
        self.cx.run_until_parked();
        true
    }

    fn error(&mut self) -> Option<String> {
        self.shell.read_with(self.cx, |shell, _| {
            shell.areas.toasts.shown().map(|toast| {
                assert_eq!(toast.tone, ToastTone::Error);
                toast.text.clone()
            })
        })
    }
}

fn folder_href(path: &Path) -> String {
    let path = path.to_string_lossy().replace('\\', "/");
    let drive = if cfg!(windows) { "/" } else { "" };
    let uri = path.strip_prefix("//?/").unwrap_or(&path);
    format!("[Open folder](file://{drive}{}/)", uri.replace(' ', "%20"))
}

#[gpui::test]
fn assistant_reply_launches_explicit_local_folder_links_only_on_primary_activation(
    cx: &mut TestAppContext,
) {
    let (work, outside) = (
        Scratch::new("chat-link-work"),
        Scratch::new("chat-link-home"),
    );
    let encoded = outside.0.join("team folder");
    let literal = outside.0.join("literal%20name");
    std::fs::create_dir(&encoded).unwrap();
    std::fs::create_dir(&literal).unwrap();
    let mut chat = chat(cx, &work.0, &outside.0, true);
    chat.message(&folder_href(&encoded));
    assert!(chat.click(MouseButton::Right));
    assert!(chat.click(MouseButton::Middle));
    assert!(chat.launcher.asked().is_empty());
    assert!(chat.click(MouseButton::Left));
    chat.message("`~/literal%20name/`");
    assert!(chat.click(MouseButton::Left));
    assert_eq!(
        chat.launcher.asked(),
        [
            Launched::OpenFolder(desktop_path(encoded)),
            Launched::OpenFolder(desktop_path(literal)),
        ]
    );
    assert!(chat.error().is_none());
}

#[gpui::test]
fn assistant_folder_click_refuses_remote_missing_file_and_malformed_targets(
    cx: &mut TestAppContext,
) {
    let (work, outside) = (
        Scratch::new("chat-refuse-work"),
        Scratch::new("chat-refuse-home"),
    );
    let file = outside.0.join("file.txt");
    std::fs::write(&file, b"fixture bytes").unwrap();
    let mut chat = chat(cx, &work.0, &outside.0, false);
    for malformed in [
        "file://remote.invalid/folder/",
        "~/bad%00/",
        "~/line/#L5",
        "../folder/",
    ] {
        chat.message(&format!("[Open folder]({malformed})"));
        assert!(chat.click(MouseButton::Left));
        assert!(chat.error().is_none());
    }
    chat.message(&folder_href(&outside.0));
    assert!(chat.click(MouseButton::Left));
    let label = outside.0.to_string_lossy();
    let label = label.strip_prefix("\\\\?\\").unwrap_or(&label);
    assert_eq!(
        chat.error(),
        Some(format!("{label} is outside this workspace"))
    );
    chat.shell.update(chat.cx, |shell, cx| {
        shell.add_flow_this_computer(vec![shell.fleet.machines[0].node.unwrap()], cx);
    });
    for bad_kind in [outside.0.join("missing"), file] {
        // Start each refusal with the app's prior feedback dismissed, so
        // this click must produce its own notice in the current reply.
        chat.shell.update(chat.cx, |shell, cx| {
            if let Some(toast) = shell.areas.toasts.shown() {
                shell.areas.toasts.dismiss(toast.id);
                cx.notify();
            }
        });
        chat.message(&folder_href(&bad_kind));
        assert!(chat.shell.read_with(chat.cx, |shell, _| {
            Message::capture(shell, &Seat::SESSION, 0)
                .unwrap()
                .owner
                .local
        }));
        assert!(chat.click(MouseButton::Left));
        let expected = bad_kind.to_string_lossy();
        let expected = expected.strip_prefix(r"\\?\").unwrap_or(&expected);
        assert_eq!(
            chat.error(),
            Some(format!("{expected} is outside this workspace"))
        );
    }
    assert!(chat.launcher.asked().is_empty());
}

#[gpui::test]
fn windows_workspace_folder_spelling_does_not_grant_local_launch_authority(
    cx: &mut TestAppContext,
) {
    let outside = Scratch::new("chat-drive-home");
    let mut chat = chat(cx, Path::new("E:/demo/checkout"), &outside.0, false);
    chat.message("[Open folder](/E:/demo/some%20folder/)");
    assert!(chat.click(MouseButton::Left));
    let text = chat.error().unwrap().replace('\\', "/");
    assert_eq!(text, "E:/demo/some folder is outside this workspace");
    assert!(chat.launcher.asked().is_empty());
}

#[gpui::test]
fn assistant_folder_click_reports_the_desktop_rejecting_a_validated_directory(
    cx: &mut TestAppContext,
) {
    let (work, outside) = (
        Scratch::new("chat-os-refuse-work"),
        Scratch::new("chat-os-refuse-home"),
    );
    let rejected = outside.0.join("validated-folder");
    std::fs::create_dir(&rejected).unwrap();
    let directory = desktop_path(rejected);
    let mut chat = chat(cx, &work.0, &outside.0, true);
    chat.launcher.refuse_folder();
    chat.message(&folder_href(&directory));
    assert!(chat.launcher.asked().is_empty());
    assert!(chat.error().is_none());
    assert!(chat.click(MouseButton::Left));
    assert_eq!(
        chat.launcher.asked(),
        [Launched::OpenFolder(directory.clone())]
    );
    assert_eq!(
        chat.error(),
        Some(format!("{} is outside this workspace", directory.display()))
    );
}

#[gpui::test]
fn obsolete_assistant_folder_actions_cannot_follow_a_new_message_route_or_host(
    cx: &mut TestAppContext,
) {
    let (work, outside) = (
        Scratch::new("chat-stale-work"),
        Scratch::new("chat-stale-home"),
    );
    let mut chat = chat(cx, &work.0, &outside.0, true);
    let text = folder_href(&outside.0);
    chat.message(&text);
    let href = text
        .strip_prefix("[Open folder](")
        .unwrap()
        .strip_suffix(')')
        .unwrap();
    let folder = AssistantFolder::parse(href, true, cfg!(windows)).unwrap();
    chat.shell.update(chat.cx, |shell, cx| {
        let old = Message::capture(shell, &Seat::SESSION, 0).unwrap();
        old.open(folder.clone(), shell, cx);
        assert!(shell.areas.conversation.folder_links.pending.is_some());
        reply(shell, chat.session, 2, " changed");
        assert!(!old.is_current(shell));
        old.open(folder.clone(), shell, cx);
    });
    chat.cx.run_until_parked();
    assert!(chat.launcher.asked().is_empty());
    let old = chat.shell.read_with(chat.cx, |shell, _| {
        Message::capture(shell, &Seat::SESSION, 0).unwrap()
    });
    chat.message(&text);
    chat.shell.update(chat.cx, |shell, cx| {
        old.open(folder.clone(), shell, cx);
        assert!(!old.is_current(shell));
        let old = Message::capture(shell, &Seat::SESSION, 0).unwrap();
        shell.route = Route::Board;
        old.open(folder.clone(), shell, cx);
        old.launch_failed(&folder, shell, cx);
        assert!(!old.is_current(shell));
        shell.route = Route::Session;
        let mut epochs = ConnectionEpochs::default();
        let _old_epoch = epochs
            .admit(
                MachineKey::from_book("fixture"),
                old.owner.connection.as_ref().unwrap().node(),
            )
            .unwrap();
        let replacement = epochs
            .admit(MachineKey::from_book("fixture"), NodeId::random())
            .unwrap();
        shell.fleet.machines[0].node = Some(replacement.node());
        shell.fleet.machines[0].connection_epoch = Some(replacement.epoch());
        shell.add_flow_this_computer(vec![replacement.node()], cx);
        old.open(folder, shell, cx);
        assert!(!old.is_current(shell));
        assert!(
            !Message::capture(shell, &Seat::SESSION, 0)
                .unwrap()
                .owner
                .local
        );
    });
    chat.cx.run_until_parked();
    assert!(chat.launcher.asked().is_empty());
    assert!(chat.error().is_none());
}

#[cfg(unix)]
#[gpui::test]
fn a_folder_spelled_under_the_checkout_cannot_use_an_outside_symlink(cx: &mut TestAppContext) {
    let (work, outside) = (
        Scratch::new("chat-boundary-work"),
        Scratch::new("chat-boundary-home"),
    );
    let entry = work.0.join("entry");
    let root_alias = outside.0.join("checkout");
    std::os::unix::fs::symlink(&outside.0, &entry).unwrap();
    std::os::unix::fs::symlink(&work.0, &root_alias).unwrap();
    let mut chat = chat(cx, &root_alias, &outside.0, true);
    chat.message(&folder_href(&entry));
    assert!(chat.click(MouseButton::Left));
    assert!(chat.launcher.asked().is_empty());
    assert!(chat.error().is_none());
}

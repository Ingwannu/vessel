//! Native Files open and byte delivery through the real image renderer.

use std::sync::Arc;

use gpui::{AppContext as _, Entity, IntoElement, Render, TestAppContext};
use vessel_app_kit::Scheme;
use vessel_app_link::workspace::{Answer, ImageBytes, ReadImage};
use vessel_proto::workspace::panel_files::{FILE_PANELS_PROTOCOL, FileRevision, FileSize};
use vessel_proto::workspace::{ContentHash, WorkspaceRoot};
use vessel_proto::{ProjectId, SessionId};

use super::super::{Place, Target};
use super::{Context, Shell, Tokens, Window, div, image};

struct Probe(Entity<Shell>);

impl Render for Probe {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        self.0.update(cx, |shell, cx| {
            let panel = &shell.areas.workspace.code;
            let Some(image_panel) = panel
                .files
                .viewer
                .as_ref()
                .and_then(|viewer| viewer.look.image.as_ref())
            else {
                return div().into_any_element();
            };
            image(shell, image_panel, &Tokens::of(Scheme::Dark), window, cx)
        })
    }
}

fn image_bytes(
    shell: &mut Shell,
    ask: &ReadImage,
    bytes: &'static [u8],
    cx: &mut Context<'_, Shell>,
) {
    assert!(shell.workspace_answer(
        "fixture",
        Answer::ImageRead {
            ask: ask.clone(),
            result: Ok(ImageBytes {
                bytes: Arc::from(bytes),
                revision: FileRevision {
                    size: FileSize(u64::try_from(bytes.len()).unwrap()),
                    hash: ContentHash::from_sha256([1; 32]),
                },
            }),
        },
        cx,
    ));
}

#[gpui::test]
fn files_image_open_reports_decode_failure_and_displays_the_next_valid_image(
    cx: &mut TestAppContext,
) {
    crate::shell::language_tests::init(cx);
    let (probe, cx) =
        cx.add_window_view(|window, cx| Probe(cx.new(|cx| Shell::without_io(window, cx))));
    let shell = probe.read_with(cx, |probe, _| probe.0.clone());
    let root = WorkspaceRoot::Project {
        project: ProjectId::random(),
    };
    let ask = ReadImage {
        root,
        path: "fixture.png".parse().unwrap(),
    };
    shell.update(cx, |shell, cx| {
        let mut machine = vessel_app_view::Machine::unreachable("fixture".to_owned(), "test");
        machine.protocol = FILE_PANELS_PROTOCOL;
        shell.fleet.machines.push(machine);
        shell.areas.workspace.code.target = Some(Target {
            machine: "fixture".to_owned(),
            session: SessionId::random(),
            place: Place::Root(root),
            cwd: None,
            receipt: None,
        });
        shell.open_file(ask.path.clone(), cx);
        image_bytes(shell, &ask, b"invalid PNG", cx);
    });
    probe.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    assert!(cx.debug_bounds("code-image-failed").is_some());
    assert!(cx.debug_bounds("code-image-ready").is_none());

    shell.update(cx, |shell, cx| {
        image_bytes(
            shell,
            &ask,
            include_bytes!("../../../composer/files/select/clipboard.png"),
            cx,
        );
    });
    probe.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    assert!(cx.debug_bounds("code-image-failed").is_none());
    assert!(cx.debug_bounds("code-image-ready").is_some());
}

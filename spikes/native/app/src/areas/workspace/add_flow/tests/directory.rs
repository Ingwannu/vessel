use super::*;
use std::path::Path;
use vessel_proto::NodeId;
use vessel_proto::workspace::{ProjectInfo, ProjectState};

#[gpui::test]
fn a_new_directory_result_from_the_replaced_host_keeps_the_name_page(cx: &mut TestAppContext) {
    let (shell, cx, mut scene) = setup(cx);
    shell.update_in(cx, |shell, window, cx| {
        let name = machine(shell, &scene, PROJECT_DIRECTORY_PROTOCOL);
        shell.open_add_flow_methods(Some(name.clone()), window, cx);
        shell.add_flow_choose(RowAction::Method(Method::NewDirectory), window, cx);
        let suggested = scene.request(shell.fixture_link());
        assert!(
            matches!(&suggested, Ok(Call::SuggestFolders(_))),
            "{suggested:?}"
        );
        scene
            .reply(
                shell.fixture_link(),
                Outcome::Ok(Reply::SuggestFolders(FolderSuggestions {
                    folders: Vec::new(),
                    more: false,
                })),
            )
            .unwrap();
        let (from, answer) = workspace_answer(&mut scene, shell);
        assert!(shell.workspace_answer(&from, answer, cx));
        assert!(
            render::rows_of(shell)
                .iter()
                .any(|row| { row.action == RowAction::Parent("~/dev".to_owned()) })
        );
        shell.add_flow_choose(RowAction::Parent("~/code".to_owned()), window, cx);
        shell.add_flow_typed("notes".to_owned(), cx);
        shell.add_flow_key(CommandKey::Enter, window, cx);
        let created = scene.request(shell.fixture_link());
        assert!(
            matches!(&created, Ok(Call::CreateProjectDirectory(ask))
                if ask.parent == Path::new("~/code") && ask.name.as_str() == "notes"),
            "{created:?}"
        );
        let project = ProjectInfo {
            id: ProjectId::random(),
            name: "notes".parse().unwrap(),
            root: "/home/fixture/code/notes".into(),
            directory_identity: None,
            git: false,
            default_branch: None,
            state: ProjectState::Ready,
            created_at: chrono::DateTime::UNIX_EPOCH,
            revision: 0,
        };
        scene
            .reply(
                shell.fixture_link(),
                Outcome::Ok(Reply::CreateProjectDirectory(project)),
            )
            .unwrap();
        let (from, answer) = workspace_answer(&mut scene, shell);
        assert_eq!(from, name);
        assert!(matches!(
            &answer,
            Answer::DirectoryCreated { result: Ok(_), .. }
        ));

        shell.fleet.machines[0].node = Some(NodeId::random());
        assert!(shell.workspace_answer(&from, answer, cx));
        let sheet = &shell.areas.workspace.add_flow;
        let open = sheet
            .open
            .as_ref()
            .expect("a replacement host keeps the sheet");
        assert_eq!(open.flow.page().kind.id(), PageId::NewDirectoryName);
        assert_eq!(open.flow.page().field, "notes");
        assert!(!open.flow.page().submitting);
        assert!(open.flow.page().error.is_some());
        assert!(sheet.after.is_none());
        scene.close(shell.fixture_link()).unwrap();
    });
}

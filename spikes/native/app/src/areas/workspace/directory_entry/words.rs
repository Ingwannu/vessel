//! Copy for the workspace registry page, used in Settings and its destination.

use vessel_app_view::Lang;

use crate::shell::Shell;

pub(in crate::areas::workspace) struct Words {
    pub(in crate::areas::workspace) workspaces: &'static str,
    pub(super) projects: &'static str,
    pub(super) directory: &'static str,
    pub(super) open: &'static str,
    pub(super) older: &'static str,
    pub(super) refresh: &'static str,
    pub(super) archived: &'static str,
    pub(super) restore: &'static str,
    pub(super) retired: &'static str,
    pub(super) waiting: &'static str,
    pub(super) empty: &'static str,
}

const EN: Words = Words {
    workspaces: "Workspaces",
    projects: "Projects",
    directory: "Directory on this machine",
    open: "Open workspace by directory",
    older: "Opening by directory requires a newer machine.",
    refresh: "Refresh workspace",
    archived: "This workspace is archived.",
    restore: "Restore workspace",
    retired: "The original machine is no longer connected.",
    waiting: "Waiting for the workspace registry…",
    empty: "No sessions in this workspace yet.",
};

const KO: Words = Words {
    workspaces: "작업 공간",
    projects: "프로젝트",
    directory: "이 컴퓨터의 디렉터리",
    open: "디렉터리로 작업 공간 열기",
    older: "디렉터리로 열려면 이 컴퓨터를 업데이트해야 합니다.",
    refresh: "작업 공간 새로 고침",
    archived: "보관된 작업 공간입니다.",
    restore: "작업 공간 복원",
    retired: "원래 컴퓨터의 연결이 끊겼습니다.",
    waiting: "작업 공간 목록을 기다리는 중…",
    empty: "이 작업 공간에 아직 세션이 없습니다.",
};

impl Words {
    pub(in crate::areas::workspace) fn for_shell(shell: &Shell) -> &'static Self {
        match shell.t.lang {
            Lang::En => &EN,
            Lang::Ko => &KO,
        }
    }
}

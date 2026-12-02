//! The board's words beyond its lanes and phrases (those are `app.rs`'s):
//! its scope, its empty states, a card's origin and actions, and the
//! archive; in English and Korean. The English is the page's
//! (`features/board/*`). See `text/mod.rs` for the convention.

use vessel_proto::ErrorCode;

use super::Lang;

impl Lang {
    /// The board's words in this language.
    #[must_use]
    pub const fn board(self) -> &'static BoardWords {
        match self {
            Self::En => &EN,
            Self::Ko => &KO,
        }
    }
}

/// One language's sentences.
#[derive(Debug)]
#[expect(missing_docs, reason = "each field is named for the sentence it holds")]
pub struct BoardWords {
    pub lang: Lang,
    // An agent relation still contains an independently focusable session link.
    pub agent_of: &'static str,
    pub agent_of_after: &'static str,
}

impl BoardWords {
    /// A card's origin line for a session a paired device started.
    #[must_use]
    pub fn device(&self, id: &str) -> String {
        match self.lang {
            Lang::En => format!("device {id}"),
            Lang::Ko => format!("기기 {id}"),
        }
    }

    /// After "agent of {id}": the parent's machine, when it is another.
    #[must_use]
    pub fn elsewhere(&self, machine: &str) -> String {
        match self.lang {
            Lang::En => format!(" on {machine}"),
            Lang::Ko => format!(" ({machine})"),
        }
    }

    /// The kill confirm's title.
    #[must_use]
    pub fn kill_title(&self, id: &str) -> String {
        match self.lang {
            Lang::En => format!("Kill {id}?"),
            Lang::Ko => format!("{id} 세션을 종료할까요?"),
        }
    }

    /// The kill confirm's body.
    #[must_use]
    pub fn kill_body(&self, machine: &str) -> String {
        match self.lang {
            Lang::En => format!(
                "The agent on {machine} and everything it started stop now. The session's log stays."
            ),
            Lang::Ko => format!(
                "{machine} 머신의 에이전트와 그 에이전트가 시작한 모든 것이 지금 멈춥니다. 세션 기록은 남습니다."
            ),
        }
    }

    /// The toast after a kill.
    #[must_use]
    pub fn killed(&self, id: &str) -> String {
        match self.lang {
            Lang::En => format!("Killed {id}"),
            Lang::Ko => format!("{id} 세션을 종료했습니다"),
        }
    }

    /// Why a restore could not start a session again (the page's
    /// `againProblem`): the node's code in plain words, else its own
    /// (a conflict and a failed spawn say which).
    #[must_use]
    pub fn again_refused(&self, code: Option<ErrorCode>, message: &str) -> String {
        let (en, ko) = if code == Some(ErrorCode::Unsupported) {
            (
                "This agent cannot pick up where it left off.",
                "이 에이전트는 멈춘 곳에서 이어 가지 못합니다.",
            )
        } else if code == Some(ErrorCode::HarnessNotInstalled) {
            (
                "The agent is no longer installed on this machine.",
                "이 머신에 에이전트가 더 이상 설치되어 있지 않습니다.",
            )
        } else if code == Some(ErrorCode::Unavailable) {
            (
                "The machine is stopping; try again once it is back.",
                "머신이 멈추는 중입니다. 다시 돌아오면 시도하세요.",
            )
        } else if code == Some(ErrorCode::InvalidRequest) {
            return match self.lang {
                Lang::En => format!("Its profile is gone: {message}"),
                Lang::Ko => format!("프로필이 없어졌습니다: {message}"),
            };
        } else {
            return message.to_owned();
        };
        match self.lang {
            Lang::En => en.to_owned(),
            Lang::Ko => ko.to_owned(),
        }
    }
}

const EN: BoardWords = BoardWords {
    lang: Lang::En,
    agent_of: "agent of ",
    agent_of_after: "",
};

const KO: BoardWords = BoardWords {
    lang: Lang::Ko,
    agent_of: "",
    agent_of_after: "의 에이전트",
};

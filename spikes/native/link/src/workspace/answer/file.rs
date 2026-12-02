//! Correlating a file operation that could not be sent with its original ask.

use vessel_app_view::workspace::file_panels::DownloadFailure;
use vessel_app_view::workspace::problem::Problem;
use vessel_app_view::workspace::save::{SaveFailure, Saved};

use super::{Answer, no};
use crate::workspace::FileAsk;

pub(super) fn file_refused(ask: FileAsk, problem: &Problem) -> Answer {
    match ask {
        FileAsk::List(ask) => Answer::Listed {
            ask,
            result: no(problem),
        },
        FileAsk::Read(ask) => Answer::Read {
            ask,
            result: no(problem),
        },
        FileAsk::Save(save) => Answer::Saved {
            root: save.root,
            path: save.path,
            saved: Saved::Failed(SaveFailure::Call(problem.clone())),
        },
        FileAsk::Find(ask) => Answer::Found {
            ask,
            result: no(problem),
        },
        FileAsk::Grep(ask) => Answer::Grepped {
            ask,
            result: no(problem),
        },
        FileAsk::Path(change) => Answer::PathChanged {
            change,
            result: no(problem),
        },
        FileAsk::Observe(ask) => Answer::Observed {
            ask,
            result: no(problem),
        },
        FileAsk::Duplicate(ask) => Answer::Duplicated {
            ask,
            result: no(problem),
        },
        FileAsk::Inspect(ask) => Answer::Inspected {
            ask,
            result: no(problem),
        },
        FileAsk::Image(ask) => Answer::ImageRead {
            ask,
            result: Err(DownloadFailure::Call(problem.clone())),
        },
    }
}

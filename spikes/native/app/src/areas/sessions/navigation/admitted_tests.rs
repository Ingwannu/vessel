//! A recorded-session refusal keeps the originating screen in place.

use gpui::TestAppContext;
use vessel_app_link::{Command, sessions::Failure};
use vessel_app_view::connection::{ConnectionEpochs, MachineKey};
use vessel_app_view::sessions::NavigationTarget;
use vessel_proto::{NodeId, SessionId};

use crate::routes::Route;
use crate::shell::{Shell, language_tests};

#[gpui::test]
fn admitted_navigation_refusal_keeps_the_schedule_screen(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (view, cx) = cx.add_window_view(Shell::without_io);
    view.update_in(cx, |_shell, window, cx| {
        let (mut shell, mut commands) = language_tests::with_commands(window, cx);
        let context = ConnectionEpochs::default()
            .admit(MachineKey::from_book("original"), NodeId::random())
            .unwrap();
        let session = SessionId::random();
        shell.route = Route::Schedules;
        let _lookup = shell
            .open_session_on_connection(context.clone(), session, cx)
            .unwrap();
        let Command::Sessions(ask) = commands.try_recv().unwrap() else {
            panic!("expected recorded-session navigation");
        };
        assert_eq!(ask.target, NavigationTarget::Admitted { context, session });
        shell.sessions_navigation_answer(ask.refused(Failure::AdmissionUnavailable), cx);
        shell.settle_sessions(window, cx);
        assert_eq!(shell.route, Route::Schedules);
        assert!(shell.areas.session.open.is_none());
        assert_eq!(
            shell.notice.as_deref(),
            Some(shell.words.sessions().navigation_original_unavailable())
        );
        assert!(commands.try_recv().is_err());
    });
}

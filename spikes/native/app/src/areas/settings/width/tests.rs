use gpui::{Modifiers, TestAppContext, px, size};
use tokio::sync::mpsc::Receiver;
use vessel_app_kit::{Scheme, SchemeChoice};
use vessel_app_link::{Command, Link};
use vessel_app_view::localization::{Locale, Translator};
use vessel_app_view::settings::Section;

use super::*;
use crate::areas::session::{content_width_for_test, set_content_width};

fn saved_width(commands: &mut Receiver<Command>) -> ContentWidth {
    std::iter::from_fn(|| commands.try_recv().ok())
        .find_map(|command| {
            if let Command::SavePrefs(prefs) = command {
                Some(prefs.settings.appearance.content_width)
            } else {
                None
            }
        })
        .unwrap()
}

#[gpui::test]
fn appearance_width_entry_and_reset_change_and_save_the_live_column(cx: &mut TestAppContext) {
    cx.update(|cx| {
        vessel_app_kit::init(cx, SchemeChoice::Fixed(Scheme::Dark)).unwrap();
    });
    let (link, mut commands) = Link::detached(32).unwrap();
    let (entity, cx) =
        cx.add_window_view(move |window, cx| Shell::with_test_link(window, cx, link));
    cx.simulate_resize(size(px(1280.0), px(900.0)));
    entity.update_in(cx, |shell, window, cx| {
        shell.open_settings(Some(Section::Appearance), window, cx);
    });
    cx.run_until_parked();
    entity.update_in(cx, |shell, window, cx| {
        let field = &shell.areas.settings.width.field;
        window.activate_window();
        field.focus(window, cx);
        field.set_text("1050.9", window, cx);
    });
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(saved_width(&mut commands).points(), Some(1050));
    assert_eq!(content_width_for_test(), Some(1050));

    entity.update_in(cx, |shell, window, cx| {
        let words = Translator::get(Locale::from_tag("ar").unwrap()).unwrap();
        shell.apply_language(words, window, cx);
        assert_eq!(
            super::super::choices::label(List::Width, shell),
            "\u{2068}١٠٥٠\u{2069} بكسل"
        );
        assert_eq!(shell.areas.settings.width.field.text(cx), "1050");
    });
    cx.run_until_parked();
    let reset = cx.debug_bounds("content-width-reset").unwrap().center();
    cx.simulate_click(reset, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(saved_width(&mut commands), ContentWidth::Comfortable);
    assert_eq!(content_width_for_test(), ContentWidth::Comfortable.points());
    assert!(cx.debug_bounds("content-width-reset").is_none());

    set_content_width(ContentWidth::Comfortable);
}

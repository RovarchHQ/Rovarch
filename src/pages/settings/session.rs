use super::bound_rows::switch_row;
use crate::state::AppState;
use adw::prelude::*;

pub fn session_group(state: &AppState) -> adw::PreferencesGroup {
    let hide_row = switch_row(
        state,
        "hide-launcher-while-playing",
        crate::i18n::tr("Hide Rovarch while playing").as_str(),
    );
    hide_row.set_subtitle(&crate::i18n::tr(
        "Closes the window once Roblox opens. Rovarch quits with the game",
    ));

    let reopen_row = switch_row(
        state,
        "open-after-exit",
        crate::i18n::tr("Open Rovarch after Roblox exits").as_str(),
    );

    let location_row = switch_row(
        state,
        "notify-server-location",
        crate::i18n::tr("Notify of server location").as_str(),
    );
    location_row.set_subtitle(&crate::i18n::tr(
        "Looks up where your server is through RoValra and shows a notification. \
         Only the server's address is sent",
    ));

    let group = adw::PreferencesGroup::builder()
        .title(crate::i18n::tr("While playing"))
        .build();
    group.add(&hide_row);
    group.add(&reopen_row);
    group.add(&location_row);
    group
}

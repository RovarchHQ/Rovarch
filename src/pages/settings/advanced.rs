use super::bound_rows::stepper_row;
use super::environment_variables::environment_variables_group;
use super::fast_flags::fast_flags_section;
use super::launch_wrapper::launch_wrapper_group;
use super::rosemary_options::advanced_graphics_group;
use crate::i18n::tr;
use crate::state::AppState;
use adw::prelude::*;

const MAX_VIDEO_MEMORY_MB: u32 = 65536;
const VIDEO_MEMORY_STEP_MB: u32 = 256;

pub fn advanced_section(state: &AppState) -> gtk::Box {
    let section = gtk::Box::new(gtk::Orientation::Vertical, 18);

    let warning = gtk::Label::builder()
        .label(tr("⚠️ Advanced settings\n\
             These options can break Rovarch or Roblox if misconfigured. \
             Only change them if you know what you're doing."))
        .wrap(true)
        .justify(gtk::Justification::Center)
        .css_classes(["dim-label", "caption"])
        .build();
    section.append(&warning);
    section.append(&advanced_graphics_group(state));
    section.append(&resource_limits_group(state));
    section.append(&launch_wrapper_group(state));
    section.append(&environment_variables_group(state));
    section.append(&fast_flags_section(state));

    section
}

fn resource_limits_group(state: &AppState) -> adw::PreferencesGroup {
    let cores = std::thread::available_parallelism().map_or(1, |cores| cores.get()) as u32;
    let cpu_row = stepper_row(
        state,
        "cpu-core-limit",
        "Limit CPU cores",
        "Experimental. 0 lets Roblox use every core",
        0,
        cores,
        1,
    );
    let vram_row = stepper_row(
        state,
        "video-memory-mb",
        "Video memory (MB)",
        "Tells Roblox how much video memory you have. 0 detects it. Raise it if textures look blurry on an integrated GPU",
        0,
        MAX_VIDEO_MEMORY_MB,
        VIDEO_MEMORY_STEP_MB,
    );

    let group = adw::PreferencesGroup::builder()
        .title(tr("Resource limits"))
        .build();
    group.add(&cpu_row);
    group.add(&vram_row);
    group
}

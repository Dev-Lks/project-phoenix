pub mod backdrop;
pub mod cards;
pub mod events;
pub mod forum_kit;
pub mod host;
pub mod loader;
pub mod state;
pub mod thread_create;
pub mod thread_menu;
pub mod thread_resize;
pub mod view;

pub use host::ForumHost;

#[cfg(all(test, target_os = "linux"))]
#[used]
#[unsafe(link_section = ".init_array")]
static ARM_BEFORE_MAIN: extern "C" fn() = {
    extern "C" fn arm_before_main() {
        phoenix_api::paths::sandbox();
        phoenix_i18n::use_test_defaults();
    }
    arm_before_main
};

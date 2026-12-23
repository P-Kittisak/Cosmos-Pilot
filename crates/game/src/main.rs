//! นักบินเอกภพ: ขับยานสำรวจดาวและเหตุการณ์ในขนาดจริง

mod audio;
mod engine;
mod gl;
mod input;
mod stage;
mod store;
mod tags;
mod ui;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(ui::App);
}

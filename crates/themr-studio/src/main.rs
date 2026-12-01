mod app;
mod components;
mod state;
mod storage;

fn main() {
    leptos::mount::mount_to_body(app::App);
}

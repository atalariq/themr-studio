mod app;
mod chrome;
mod components;
mod role_help;
mod state;
mod storage;

fn main() {
    leptos::mount::mount_to_body(app::App);
}

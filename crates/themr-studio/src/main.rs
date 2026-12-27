mod app;
mod backup;
mod chrome;
mod components;
mod dom;
mod live;
mod role_help;
mod share_link;
mod state;
mod storage;

fn main() {
    leptos::mount::mount_to_body(app::App);
}

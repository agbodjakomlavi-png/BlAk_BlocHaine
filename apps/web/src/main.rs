#![allow(non_snake_case)]

mod app;
mod components;
mod layouts;
mod pages;
mod wallet;

use app::App;

fn main() {
    dioxus::launch(App);
}

#![windows_subsystem = "windows"]

mod application;
mod bootstrap;
mod features;
mod lifecycle;
mod mainwin;
mod paths;
mod startup;
mod topmost;

fn main() {
  bootstrap::run();
}

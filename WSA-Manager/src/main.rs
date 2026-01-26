mod logic;
mod app;

use iced::{Application, Settings};
use app::WsaManager;

pub fn main() -> iced::Result {
    WsaManager::run(Settings::default())
}

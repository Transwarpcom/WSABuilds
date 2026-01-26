use iced::{
    executor, Application, Command, Element, Length, Settings, Theme,
    widget::{button, column, row, text},
};
use crate::logic::{wsa, i18n::{self, Language}};
use anyhow::Result;

pub struct WsaManager {
    current_language: Language,
    current_tab: Tab,
    wsa_status: wsa::WsaStatus,
    status_message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Dashboard,
    Install,
    Sideload,
    Backup,
}

#[derive(Debug, Clone)]
pub enum Message {
    TabSelected(Tab),
    LanguageChanged(Language),
    CheckStatus,
    StatusChecked(Result<wsa::WsaStatus, String>),
}

impl Application for WsaManager {
    type Executor = executor::Default;
    type Message = Message;
    type Theme = Theme;
    type Flags = ();

    fn new(_flags: ()) -> (Self, Command<Message>) {
        let lang = Language::EnUs; 
        
        (
            WsaManager {
                current_language: lang,
                current_tab: Tab::Dashboard,
                wsa_status: wsa::WsaStatus::Unknown("Initializing...".to_string()),
                status_message: String::new(),
            },
            Command::perform(async_check_status(), |r| match r {
                 Ok(s) => Message::StatusChecked(Ok(s)),
                 Err(e) => Message::StatusChecked(Err(e.to_string())),
            })
        )
    }

    fn title(&self) -> String {
        i18n::translate(self.current_language, "app_title")
    }

    fn update(&mut self, message: Message) -> Command<Message> {
        match message {
            Message::TabSelected(tab) => {
                self.current_tab = tab;
                Command::none()
            }
            Message::LanguageChanged(lang) => {
                self.current_language = lang;
                Command::none()
            }
            Message::CheckStatus => {
                Command::perform(async_check_status(), |r| match r {
                     Ok(s) => Message::StatusChecked(Ok(s)),
                     Err(e) => Message::StatusChecked(Err(e.to_string())),
                })
            }
            Message::StatusChecked(result) => {
                match result {
                    Ok(status) => {
                        self.wsa_status = status;
                        self.status_message = "Status updated".to_string();
                    }
                    Err(e) => {
                        self.status_message = format!("Error checking status: {}", e);
                    }
                }
                Command::none()
            }
        }
    }

    fn view(&self) -> Element<Message> {
        let sidebar = column![
            button(text(i18n::translate(self.current_language, "tab_dashboard")))
                .on_press(Message::TabSelected(Tab::Dashboard))
                .width(Length::Fill),
            button(text(i18n::translate(self.current_language, "tab_install")))
                .on_press(Message::TabSelected(Tab::Install))
                .width(Length::Fill),
            button(text(i18n::translate(self.current_language, "tab_sideload")))
                .on_press(Message::TabSelected(Tab::Sideload))
                .width(Length::Fill),
            button(text(i18n::translate(self.current_language, "tab_backup")))
                .on_press(Message::TabSelected(Tab::Backup))
                .width(Length::Fill),
            
            row![
                button("En").on_press(Message::LanguageChanged(Language::EnUs)),
                button("Zh").on_press(Message::LanguageChanged(Language::ZhCn)),
            ].spacing(10)
        ]
        .spacing(10)
        .padding(10)
        .width(Length::Fixed(200.0));

        let content = match self.current_tab {
            Tab::Dashboard => self.view_dashboard(),
            Tab::Install => self.view_install(),
            Tab::Sideload => self.view_sideload(),
            Tab::Backup => self.view_backup(),
        };

        row![sidebar, content].into()
    }
}

impl WsaManager {
    fn view_dashboard(&self) -> Element<Message> {
        let status_text = match &self.wsa_status {
            wsa::WsaStatus::NotInstalled => i18n::translate(self.current_language, "status_not_installed"),
            wsa::WsaStatus::Stopped => i18n::translate(self.current_language, "status_stopped"),
            wsa::WsaStatus::Running => i18n::translate(self.current_language, "status_running"),
            wsa::WsaStatus::Unknown(s) => format!("Unknown: {}", s),
        };

        column![
            text(i18n::translate(self.current_language, "tab_dashboard")).size(30),
            text(format!("Status: {}", status_text)).size(20),
            button(text("Refresh Status")).on_press(Message::CheckStatus),
            text(&self.status_message)
        ]
        .padding(20)
        .spacing(20)
        .into()
    }

    fn view_install(&self) -> Element<Message> {
        column![
             text(i18n::translate(self.current_language, "tab_install")).size(30),
             text("Feature coming soon...") 
        ]
        .padding(20)
        .into()
    }

    fn view_sideload(&self) -> Element<Message> {
        column![
             text(i18n::translate(self.current_language, "tab_sideload")).size(30),
             text("Feature coming soon...") 
        ]
        .padding(20)
        .into()
    }
    
    fn view_backup(&self) -> Element<Message> {
        column![
             text(i18n::translate(self.current_language, "tab_backup")).size(30),
             text("Feature coming soon...") 
        ]
        .padding(20)
        .into()
    }
}

async fn async_check_status() -> Result<wsa::WsaStatus> {
    wsa::check_status()
}

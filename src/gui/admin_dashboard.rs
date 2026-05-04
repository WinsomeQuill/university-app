use crate::Message;
use crate::db::User;
use iced::Element;
use iced::widget::{container, text};

pub struct AdminDashboard;

impl AdminDashboard {
    pub fn new() -> Self {
        Self
    }

    pub fn view(&self, user: &User) -> Element<'_, Message> {
        container(text(format!("Администратор: {}", user.login))).into()
    }
}

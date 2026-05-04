use crate::{Message, db::User, gui::sidebar::sidebar};
use iced::{
    Element, Length, Padding,
    widget::{Button, Column, Space, column, container, row, text},
};
use std::num::NonZeroU32;

/// Структура данных профиля пользователя
#[derive(Debug, Clone, Default)]
pub struct ProfileData {
    /// ФИО пользователя
    pub full_name: String,
    /// Роль
    pub role: String,
    /// Дата регистрации
    pub registration_date: String,
    /// Специальность (только для студента)
    pub specialty: Option<String>,
    /// Дисциплины, которые ведет (только для преподавателя)
    pub disciplines: Option<Vec<String>>,
    /// Звание (доцент, доктор. Только для преподавателя)
    pub academic_title: Option<String>,
}

pub struct ProfilePage {
    profile: ProfileData,
}

impl ProfilePage {
    pub fn new() -> Self {
        let profile = ProfileData::default();
        Self { profile }
    }

    pub fn view(&self, user: &User) -> Element<'_, Message> {
        // Основной контент: информация о пользователе
        let content = Column::new()
            .push(text("Профиль пользователя").size(24))
            .push(text(format!("ФИО: {}", self.profile.full_name)).size(18))
            .push(text(format!("Роль: {}", self.profile.role)).size(18))
            .push(
                text(format!(
                    "Дата регистрации: {}",
                    self.profile.registration_date
                ))
                .size(16),
            )
            .spacing(10);

        // Дополнительные поля в зависимости от роли
        let content = match self.profile.role.as_str() {
            "Студент" => {
                let specialty = self.profile.specialty.as_deref().unwrap_or("Не указана");
                content.push(text(format!("Специальность: {}", specialty)).size(16))
            }
            "Преподаватель" => {
                let disciplines = self
                    .profile
                    .disciplines
                    .as_ref()
                    .map(|d| d.join(", "))
                    .unwrap_or_else(|| "Нет дисциплин".to_string());
                let title = self
                    .profile
                    .academic_title
                    .as_deref()
                    .unwrap_or("Не указано");
                content
                    .push(text(format!("Дисциплины: {}", disciplines)).size(16))
                    .push(text(format!("Звание: {}", title)).size(16))
            }
            _ => content,
        };

        // FIX: Опасный as u32
        let sidebar = sidebar(NonZeroU32::new(user.role.id as u32).unwrap());

        let header_row = row![
            text(format!("Добро пожаловать, {}!", user.login)).size(20),
            Space::new().width(Length::Fill),
            Button::new("Выйти").on_press(Message::Logout),
        ]
        .padding(10);

        container(row![
            sidebar,
            column![header_row, content]
                .spacing(15)
                .padding(Padding::from([0, 10])),
        ])
        .into()
    }
}
